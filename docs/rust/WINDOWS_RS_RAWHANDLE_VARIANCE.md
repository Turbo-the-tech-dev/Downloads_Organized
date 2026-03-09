# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo windows-rs: RawHandle<T> Variance Analysis — Elite 2026        ║
# ║ Bivariant branding • Zero-cost type tagging • FFI safety isolation         ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── Core Definition ────────────────────────────────────────────────────────
# windows-rs/src/Windows/Win32/Foundation.rs (Simplified)

pub struct RawHandle<T> {
    pub handle: HANDLE,                    # *mut c_void / isize
    _phantom: PhantomData<*const ()>,      # explicit bivariant marker
}

# ─── Why Bivariance? (Rationale) ───────────────────────────────────────────

# 1. Goal: Prevent accidental lifetime / variance leakage
#   RawHandle<T> appears in thousands of generated Win32/COM signatures.
#   Bivariance (via *const ()) kills variance completely:
#     - No Covariance (upcasting forbidden)
#     - No Contravariance (downcasting forbidden)
#   T is strictly a monomorphization tag.

# 2. Strong type branding without variance penalty
#   RawHandle<ID3D12Device> != RawHandle<HANDLE>
#   The types are distinct at compile time, but no subtyping relationship 
#   exists between them. This matches the reality of Win32 handles: they are 
#   opaque integers that don't follow Rust's reference-style subtyping.

# 3. FFI pointer / integer semantics
#   HANDLE values are Copy + Send + Sync.
#   Bivariance ensures that generic RawHandle<T> doesn't pick up unwanted 
#   constraints from T that would interfere with blanket Send/Sync impls.


# ─── Rejected Alternatives ──────────────────────────────────────────────────

# • PhantomData<T>       → Covariant   → Allowed unwanted upcasting.
# • PhantomData<fn(T)>   → Contravariant → Wrong direction for resources.
# • PhantomData<*mut T>  → Invariant   → Overkill, adds fake drop glue.
# • No PhantomData       → Bivariant (default) → But less explicit/future-proof.


# ─── Summary for the Morpher ────────────────────────────────────────────────
# windows-rs chose explicit bivariance (*const ()) for maximum clarity.
#   - Zero-cost type tag.
#   - No variance leakage.
#   - Matches raw pointer / FFI value semantics.
#   - Prevents any subtyping surprises across Win32/COM handle types.

# Safe wrappers (HandleRef, OwnedHandle) manage the actual safety surface.

Beep-bwoop. Zzzt-whirrr dweet-trill!
