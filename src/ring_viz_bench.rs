// ──────────────────────────────────────────────────────────────────────────────
// Extended Micro-benchmark suite: RingVizSink variants + MPMC + Sharding
// Goal: Stress-test high-concurrency memory shape telemetry
// ──────────────────────────────────────────────────────────────────────────────

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::ptr;
use std::alloc::{alloc, Layout, dealloc};
use std::thread;

const ITERATIONS: usize = 1_000_000;
const RING_CAPACITY: usize = 1 << 14; 
const THREAD_COUNT: usize = 4;

#[repr(C, align(32))]
#[derive(Clone, Copy)]
pub struct MemoryShape {
    pub size: usize,
    pub align: usize,
    pub freq: usize,
    pub hot: bool,
}

// ──────────────────────────────────────────────────────────────────────────────
// MPMC Ring (Vyukov bounded ring)
struct MpmcRing {
    capacity: usize,
    mask: usize,
    buffer: *mut Slot,
    enqueue_pos: AtomicUsize,
    dequeue_pos: AtomicUsize,
}

#[repr(C, align(64))]
struct Slot {
    sequence: AtomicUsize,
    data: (usize, MemoryShape),
}

unsafe impl Send for MpmcRing {}
unsafe impl Sync for MpmcRing {}

impl MpmcRing {
    fn new(capacity: usize) -> Self {
        assert!(capacity.is_power_of_two());
        let layout = Layout::array::<Slot>(capacity).unwrap();
        let buffer = unsafe { alloc(layout) as *mut Slot };
        for i in 0..capacity {
            unsafe { (*buffer.add(i)).sequence.store(i, Ordering::Relaxed) };
        }
        Self {
            capacity,
            mask: capacity - 1,
            buffer,
            enqueue_pos: AtomicUsize::new(0),
            dequeue_pos: AtomicUsize::new(0),
        }
    }

    fn try_push(&self, id: usize, shape: MemoryShape) -> bool {
        let mut pos = self.enqueue_pos.load(Ordering::Relaxed);
        loop {
            let slot = unsafe { &*self.buffer.add(pos & self.mask) };
            let seq = slot.sequence.load(Ordering::Acquire);
            let diff = (seq as isize).wrapping_sub(pos as isize);

            if diff == 0 {
                if self.enqueue_pos.compare_exchange_weak(pos, pos + 1, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                    unsafe { ptr::write(ptr::addr_of!(slot.data) as *mut _, (id, shape)) };
                    slot.sequence.store(pos + 1, Ordering::Release);
                    return true;
                }
            } else if diff < 0 {
                return false;
            } else {
                pos = self.enqueue_pos.load(Ordering::Relaxed);
            }
        }
    }

    fn try_pop(&self) -> Option<(usize, MemoryShape)> {
        let mut pos = self.dequeue_pos.load(Ordering::Relaxed);
        loop {
            let slot = unsafe { &*self.buffer.add(pos & self.mask) };
            let seq = slot.sequence.load(Ordering::Acquire);
            let diff = (seq as isize).wrapping_sub((pos + 1) as isize);

            if diff == 0 {
                if self.dequeue_pos.compare_exchange_weak(pos, pos + 1, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                    let data = unsafe { ptr::read(ptr::addr_of!(slot.data)) };
                    slot.sequence.store(pos.wrapping_add(self.mask).wrapping_add(1), Ordering::Release);
                    return Some(data);
                }
            } else if diff < 0 {
                return None;
            } else {
                pos = self.dequeue_pos.load(Ordering::Relaxed);
            }
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Sharded MPSC Ring
struct ShardedMpsc {
    shards: Vec<Arc<MpmcRing>>, // Simple sharding for MPMC
}

impl ShardedMpsc {
    fn new(count: usize, cap_per_shard: usize) -> Self {
        let mut shards = Vec::new();
        for _ in 0..count {
            shards.push(Arc::new(MpmcRing::new(cap_per_shard)));
        }
        Self { shards }
    }

    fn push(&self, thread_id: usize, id: usize, shape: MemoryShape) {
        let shard = &self.shards[thread_id % self.shards.len()];
        while !shard.try_push(id, shape) {
            std::hint::spin_loop();
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Execution

fn main() {
    let shape = MemoryShape { size: 4096, align: 64, freq: 0, hot: false };

    println!("--- High Contention Micro-Benchmark ({} ops) ---", ITERATIONS);

    // 1. MPMC Bench
    {
        let ring = Arc::new(MpmcRing::new(RING_CAPACITY));
        let start = Instant::now();
        let mut handles = vec![];
        for t in 0..THREAD_COUNT {
            let r = Arc::clone(&ring);
            handles.push(thread::spawn(move || {
                for i in 0..(ITERATIONS / THREAD_COUNT) {
                    while !r.try_push(t * 1000 + i, shape) {
                        std::hint::spin_loop();
                    }
                }
            }));
        }
        // Drain thread
        let r_drain = Arc::clone(&ring);
        let drain_handle = thread::spawn(move || {
            let mut count = 0;
            while count < ITERATIONS {
                if r_drain.try_pop().is_some() { count += 1; }
            }
        });

        for h in handles { h.join().unwrap(); }
        drain_handle.join().unwrap();
        let duration = start.elapsed();
        println!("MPMC Bounded Ring:  {:?} ({:.2} Mop/s)", duration, (ITERATIONS as f64 / duration.as_secs_f64()) / 1e6);
    }

    // 2. Sharded MPMC Bench
    {
        let shards = Arc::new(ShardedMpsc::new(THREAD_COUNT, RING_CAPACITY / THREAD_COUNT));
        let start = Instant::now();
        let mut handles = vec![];
        for t in 0..THREAD_COUNT {
            let s = Arc::clone(&shards);
            handles.push(thread::spawn(move || {
                for i in 0..(ITERATIONS / THREAD_COUNT) {
                    s.push(t, t * 1000 + i, shape);
                }
            }));
        }
        // Multi-drain
        let s_drain = Arc::clone(&shards);
        let drain_handle = thread::spawn(move || {
            let mut count = 0;
            while count < ITERATIONS {
                for shard in &s_drain.shards {
                    if shard.try_pop().is_some() { count += 1; }
                }
            }
        });

        for h in handles { h.join().unwrap(); }
        drain_handle.join().unwrap();
        let duration = start.elapsed();
        println!("Sharded MPSC Ring:  {:?} ({:.2} Mop/s)", duration, (ITERATIONS as f64 / duration.as_secs_f64()) / 1e6);
    }
}
