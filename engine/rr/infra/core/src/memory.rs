//! memory/ — authority-tagged bump allocator + slab skeleton.
//!
//! IPO-Pass: alloc/dealloc stubs compile + pass through.
//! Phase 2: slab reclaim + guard pages.

#[cfg(feature = "std_stub")]
extern crate alloc;

/// Allocate `size` bytes tagged with `authority_id`.
/// IPO stub: returns null in no_std; in std_stub, leaks a Vec for testing.
#[cfg(not(feature = "std_stub"))]
pub fn alloc_tagged(_size: usize, _authority_id: u64) -> *mut u8 {
    core::ptr::null_mut()
}

#[cfg(feature = "std_stub")]
pub fn alloc_tagged(size: usize, _authority_id: u64) -> *mut u8 {
    let mut v = alloc::vec::Vec::with_capacity(size);
    let ptr = v.as_mut_ptr();
    core::mem::forget(v);
    ptr
}

/// Dealloc — stub (Phase 2 will reclaim).
pub fn dealloc_tagged(_ptr: *mut u8, _authority_id: u64) {}

/// Slab class (Phase 2 skeleton).
#[derive(Debug, Clone, Copy)]
pub enum SlabClass {
    S8 = 8,
    S16 = 16,
    S32 = 32,
    S64 = 64,
    S128 = 128,
    S256 = 256,
}

pub fn slab_class(size: usize) -> Option<SlabClass> {
    match size {
        0..=8 => Some(SlabClass::S8),
        9..=16 => Some(SlabClass::S16),
        17..=32 => Some(SlabClass::S32),
        33..=64 => Some(SlabClass::S64),
        65..=128 => Some(SlabClass::S128),
        129..=256 => Some(SlabClass::S256),
        _ => None,
    }
}
