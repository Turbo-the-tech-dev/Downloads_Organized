# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Variance Comparison: windows-rs vs ash::vk                     ║
# ║ Two major FFI ecosystems — different variance choices, same goal           ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── 1. windows-rs RawHandle<T> (microsoft/windows-rs) ──────────────────────

pub struct RawHandle<T> {
    pub handle: HANDLE,                    # isize / *mut c_void
    _phantom: PhantomData<*const ()>,      # explicit bivariant marker
}

# Variance → BIVARIANT in T
# Rationale:
#   - Pure type-system branding / namespace tag.
#   - No safe references to T ever exposed.
#   - Prevents any subtyping direction.
#   - Matches raw integer/pointer value semantics.
#   - Explicit *const () marker for clarity & future-proofing.


# ─── 2. ash::vk::Handle<T> (ash-rs Vulkan bindings) ─────────────────────────

# Modern ash (0.38.0+ example):
pub struct Handle<T: vk::TaggedObject> {
    ptr: *mut vk::c_void,
    _marker: std::marker::PhantomData<T>, # COVARIANT in T
}

# Historical Evolution:
# • Phase 1: Raw pointers (VkDevice = *mut c_void) → Bivariant (T unused).
# • Phase 2: Typed Handle Structs → COVARIANT in T (PhantomData<T>).

# Rationale:
#   - Vulkan object model has parent-child relationships.
#   - Some code wants to treat VkDevice as a "subtype" of a broader resource.
#   - More willingness to allow covariant behavior in safe wrappers.


# ─── Side-by-Side Comparison ────────────────────────────────────────────────

# Aspect                | windows-rs RawHandle<T> | ash::vk::Handle<T>
# ──────────────────────|─────────────────────────|─────────────────────────────
# Primary storage       | HANDLE (isize)          | *mut c_void or *mut T
# PhantomData variant   | *const ()               | () or T
# Resulting variance    | BIVARIANT               | BIVARIANT or COVARIANT
# Explicit marker       | Yes (*const ())         | Sometimes (PhantomData<()>)
# Allows subtyping T→U  | No (blocks both ways)   | Sometimes yes
# Main rationale        | Strongest type isolation| Pragmatic parent-child model


# ─── Verdict ────────────────────────────────────────────────────────────────
# windows-rs → Deliberately strict bivariant (most conservative).
# ash        → Pragmatic mix, leaning toward bivariant for raw handles, 
#              covariant only when safe wrappers explicitly need it.

Beep-bwoop. Zzzt-whirrr dweet-trill!
