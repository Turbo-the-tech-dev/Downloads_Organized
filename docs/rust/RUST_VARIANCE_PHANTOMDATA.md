# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Variance Control with PhantomData — Fundamental Patterns       ║
# ║ Elite Edition 2026 • Zero-cost • Compile-time subtyping enforcement       ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── 1. Covariant over T ────────────────────────────────────────────────────
# Appears only in immutable / shared positions
# Safe to substitute T → U when U : SubtypeOf T

struct Covariant<T> {
    _marker: PhantomData<T>,           # covariant in T
}

# Allowed: Covariant<Cat>  →  Covariant<Animal>  (if Cat <: Animal)
# Sound because you only ever "receive" T.


# ─── 2. Contravariant over T ────────────────────────────────────────────────
# Appears only in function argument / consumer position
# Safe to substitute T → U when T : SubtypeOf U  (reverse direction)

struct Contravariant<T> {
    _marker: PhantomData<fn(T) -> ()>, # contravariant in T
}

# Allowed: Contravariant<Animal>  →  Contravariant<Cat>
# Sound because you can give a Cat to someone expecting an Animal.


# ─── 3. Invariant over T ────────────────────────────────────────────────────
# Appears in mutable / exclusive positions (or both input & output)
# No subtyping allowed — must match exactly

struct Invariant<T> {
    _marker: PhantomData<*mut T>,      # invariant in T
}

# Rejected: Invariant<Cat>  ≉  Invariant<Animal>
# Real-world: Vec<T>, Mutex<T>, Atomic<T> are invariant to prevent unsound writes.


# ─── 4. Bivariant ───────────────────────────────────────────────────────────
# T is ignored completely for variance purposes.

struct Bivariant<T> {
    _marker: PhantomData<*const ()>,   # bivariant (ignores T)
}


# ─── Quick Reference Table (Conceptual) ─────────────────────────────────────

# Position of T in struct          | Variance you want    | Recommended PhantomData
# ─────────────────────────────────┼──────────────────────┼──────────────────────────
# immutable field / output         │ Covariant            │ PhantomData<T>
# function argument / input        │ Contravariant        │ PhantomData<fn(T)>
# mutable field / both directions  │ Invariant            │ PhantomData<*mut T>
# erased / never used for variance │ Bivariant            │ PhantomData<*const ()>


# ─── Practical Example: Custom Rc<T> with variance control ──────────────────

struct MyRc<T: ?Sized> {
    ptr: *const MyRcInner<T>,
    _marker: PhantomData<T>,           # covariant → MyRc<Cat> <: MyRc<Animal>
}

# Rule of thumb:
#   • If your type only ever gives out T (shared ref, getter) → covariant
#   • If your type only ever consumes T (callback, writer)    → contravariant
#   • If your type both gives and takes T (cell, mutex, vec)  → invariant

Beep-bwoop. Zzzt-whirrr dweet-trill!
