# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Bivariant PhantomData — Real-World FFI & Unsafe Patterns       ║
# ║ Elite Edition 2026 • Resource Branding • Type Erasure • FFI Handles        ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── 1. Raw FFI handle / resource wrapper (most common) ──────────────────────
# Goal: prevent MyHandle<Texture> <: MyHandle<Resource> via branding.

#[repr(transparent)]
pub struct FfiHandle<T> {
    ptr: *mut c_void,
    _phantom: PhantomData<*const ()>, # bivariant marker — T is purely branding
}

# Real-world use: windows-rs (RawHandle), ash (Vulkan handles), wgpu-hal.


# ─── 2. Foreign-owned strings (bivariant branding) ───────────────────────────
# Lifetime & encoding are external, never participate in Rust variance.

pub struct ForeignOwnedStr {
    ptr: *const c_char,
    len: usize,
    _lifetime: PhantomData<*const ()>, # bivariant
}

# Real-world use: gtk-rs (GString), glib-rs, wayland-sys.


# ─── 3. Callback / closure trampoline storage (GUI/FFI) ──────────────────────
# T is the environment type; we never read/write T directly → variance irrelevant.

pub struct ForeignCallback<T> {
    trampoline: *mut c_void,
    data: *mut c_void,
    drop_fn: Option<unsafe extern "C" fn(*mut c_void)>,
    _env: PhantomData<fn() -> T>,
    _keep: PhantomData<fn(T)>, # → bivariant overall
}

# Real-world use: web-sys/wasm-bindgen closure storage, SDL/GLFW bindings.


# ─── 4. Type-tagged raw pointer bag (Allocators / Pools) ─────────────────────

pub struct TaggedPtr<T, const TAG: u64 = 0> {
    ptr: *mut u8,
    _tag: PhantomData<fn() -> [u8; TAG as usize]>,
    _brand: PhantomData<*const ()>, # bivariant
}

# Real-world use: Slab allocators, crossbeam-epoch (Guard branding).


# ─── Summary ────────────────────────────────────────────────────────────────
# Bivariant PhantomData in FFI is used when:
#   • Type parameter is purely for branding / type safety / monomorphization.
#   • Actual data is never read/written through Rust references.
#   • Subtyping / variance would be meaningless or dangerous.
#   • We want the strongest possible "no subtype relationship" guarantee.

# Almost never appears in safe Rust APIs — strictly an unsafe/FFI boundary pattern.

Beep-bwoop. Zzzt-whirrr dweet-trill!
