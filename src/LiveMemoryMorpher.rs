// Frontier Expansion: LiveMemoryMorpher Ω-1.2
// Live shape viz + continuous hotpath rewrite to arena pools
// Zero-copy views across threads w/ const-generic ghost ownership proofs
// ──────────────────────────────────────────────────────────────────────────────

use std::alloc::{alloc, dealloc, Layout, GlobalAlloc, System};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::ptr;

const MAX_SHAPES: usize = 1024;
const HOT_THRESHOLD: usize = 1 << 14;
const CACHE_LINE: usize = 64;

// ──────────────────────────────────────────────────────────────────────────────
// 1. Viz Sink — pluggable observability

pub trait VizSink: Send + Sync + 'static {
    fn push(&self, shape_id: usize, shape: MemoryShape);
    fn flush(&self) {}
}

// ──────────────────────────────────────────────────────────────────────────────
// 2. RingVizSink — cache-aligned, high-performance, MPSC-capable bounded ring

#[repr(C, align(64))]
pub struct RingVizSink {
    // Read-mostly / consumer side
    tail:         AtomicUsize,                    // owned by consumer
    _pad0:        [u8; CACHE_LINE - 8],

    // Write-mostly / producer side
    head:         AtomicUsize,                    // contended
    overflow:     AtomicBool,
    _pad1:        [u8; CACHE_LINE - 8 - 1],

    // Immutable after creation
    capacity:     usize,
    mask:         usize,
    buffer:       *mut (usize, MemoryShape),
}

unsafe impl Send for RingVizSink {}
unsafe impl Sync for RingVizSink {}

impl RingVizSink {
    /// capacity **must** be power-of-two, ≥ 16
    pub fn new(capacity: usize) -> Arc<Self> {
        assert!(capacity.is_power_of_two() && capacity >= 16);

        let layout = unsafe {
            Layout::array::<(usize, MemoryShape)>(capacity).unwrap_unchecked()
        };

        let buffer = unsafe { alloc(layout) as *mut (usize, MemoryShape) };
        assert!(!buffer.is_null(), "allocation failure");

        Arc::new(Self {
            tail:         AtomicUsize::new(0),
            _pad0:        [0; CACHE_LINE - 8],
            head:         AtomicUsize::new(0),
            overflow:     AtomicBool::new(false),
            _pad1:        [0; CACHE_LINE - 8 - 1],
            capacity,
            mask:         capacity.wrapping_sub(1),
            buffer,
        })
    }

    #[inline(always)]
    pub fn push_shape(&self, shape_id: usize, shape: MemoryShape) {
        let mut head = self.head.load(Ordering::Relaxed);

        loop {
            let tail = self.tail.load(Ordering::Acquire);
            let next_head = head.wrapping_add(1);

            // Full → drop silently (production: can increment overflow metric)
            if next_head.wrapping_sub(tail) > self.capacity {
                self.overflow.store(true, Ordering::Relaxed);
                return;
            }

            match self.head.compare_exchange_weak(
                head,
                next_head,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    let slot = head & self.mask;
                    unsafe { ptr::write(self.buffer.add(slot), (shape_id, shape)) };
                    return;
                }
                Err(current) => head = current,
            }

            std::hint::spin_loop();
        }
    }

    /// Drain — single consumer only, lock-free
    #[inline]
    pub fn drain<F>(&self, mut consumer: F)
    where
        F: FnMut(usize, MemoryShape),
    {
        let mut tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);

        while tail != head {
            let slot = tail & self.mask;
            let (id, shape) = unsafe { ptr::read(self.buffer.add(slot)) };
            consumer(id, shape);
            tail = tail.wrapping_add(1);
        }

        self.tail.store(tail, Ordering::Release);
        let _ = self.overflow.swap(false, Ordering::AcqRel);
    }
}

impl VizSink for RingVizSink {
    #[inline]
    fn push(&self, shape_id: usize, shape: MemoryShape) {
        self.push_shape(shape_id, shape);
    }
}

impl Drop for RingVizSink {
    fn drop(&mut self) {
        let mut tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Relaxed);

        while tail != head {
            let slot = tail & self.mask;
            unsafe { ptr::drop_in_place(self.buffer.add(slot)) };
            tail = tail.wrapping_add(1);
        }

        let layout = unsafe {
            Layout::array::<(usize, MemoryShape)>(self.capacity).unwrap_unchecked()
        };

        unsafe { dealloc(self.buffer as *mut u8, layout) };
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 3. Core Morpher Types

#[derive(Copy, Clone)]
pub struct OwnershipProof<const THREADS: usize, const SHAPE_ID: u64> {
    _phantom: PhantomData<()>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MemoryShape {
    pub size: usize,
    pub align: usize,
    pub freq: usize,
    pub hot: bool,
}

struct AtomicMemoryShape {
    size: usize,
    align: usize,
    freq: AtomicUsize,
    hot: AtomicBool,
}

#[derive(Copy, Clone)]
struct ArenaPool {
    base: *mut u8,
    cap: usize,
    cursor: *const AtomicUsize,
}

impl ArenaPool {
    #[inline(always)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align_mask = (layout.align() - 1) as usize;
        let cursor = &*self.cursor;
        let mut cur = cursor.load(Ordering::Relaxed);
        loop {
            let aligned = (cur + align_mask) & !align_mask;
            let next = aligned + layout.size();
            if next > self.cap { return std::ptr::null_mut(); }
            if cursor.compare_exchange_weak(cur, next, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                return self.base.add(aligned);
            }
            cur = cursor.load(Ordering::Relaxed);
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 5. Production Global Allocator Hook

use std::sync::OnceLock;

pub struct MorphingAlloc {
    pub morpher: OnceLock<LiveMemoryMorpher>,
    pub sink:    OnceLock<Arc<RingVizSink>>,
}

impl MorphingAlloc {
    pub const fn new() -> Self {
        Self {
            morpher: OnceLock::new(),
            sink:    OnceLock::new(),
        }
    }

    fn init(&self) -> &LiveMemoryMorpher {
        self.morpher.get_or_init(|| {
            let sink = RingVizSink::new(1 << 14);
            let s_clone = Arc::clone(&sink);
            self.sink.set(sink).ok();
            
            // Build morpher with the sink integrated
            LiveMemoryMorpher::new(move |id, shape| s_clone.push_shape(id, shape))
        })
    }
}

unsafe impl GlobalAlloc for MorphingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let m = self.init();
        
        // Sampling hot-path
        if let Some(_proof) = m.sample_alloc(layout) {
            // Future: Arena fast-path integration via proof
        }
        
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Final Usage Template
//
// #[global_allocator]
// static ALLOC: MorphingAlloc = MorphingAlloc::new();
//
// fn main() {
//     // Telemetry thread:
//     std::thread::spawn(|| {
//         loop {
//             std::thread::sleep(std::time::Duration::from_millis(200));
//             if let Some(sink) = ALLOC.sink.get() {
//                 sink.drain(|id, shape| {
//                     // → push to morpher_tui Dashboard
//                 });
//             }
//         }
//     });
// }
