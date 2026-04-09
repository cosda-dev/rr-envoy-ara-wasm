//! Royal memory allocator — authority-tagged, TEE-safe.
//!
//! Tiers:
//!   Phase 1: Bump allocator (no dealloc, TEE static region)
//!   Phase 2: Slab allocator (fixed-size slabs, authority-tagged, guard pages)
//!   Phase 3: Region allocator (dynamic, NUMA-aware)
//!
//! Every allocation carries: AuthorityId + ScheduleTick + size.
//! Dealloc verifies AuthorityId matches → prevents cross-actor free.

use core::ptr::null_mut;
use core::sync::atomic::{AtomicUsize, Ordering};

// ── AllocTag ──────────────────────────────────────────────────────────────────

/// Metadata prefixed to every allocation.
/// Layout: [AllocTag (24B)] [user data (N B)] [guard (4B, Phase 2)]
#[repr(C)]
pub struct AllocTag {
    pub authority_id: u64,
    pub tick:         u64,
    pub size:         u32,
    pub magic:        u32, // 0xDEAD_BEEF — integrity check
}

impl AllocTag {
    const MAGIC: u32 = 0xDEAD_BEEF;
    const SIZE: usize = core::mem::size_of::<AllocTag>();

    pub fn new(authority_id: u64, tick: u64, size: u32) -> Self {
        Self { authority_id, tick, size, magic: Self::MAGIC }
    }
    pub fn is_valid(&self) -> bool {
        self.magic == Self::MAGIC
    }
}

// ── Bump allocator (Phase 1) ──────────────────────────────────────────────────

const HEAP_SIZE: usize = 64 * 1024; // 64 KB TEE default
static mut HEAP: [u8; HEAP_SIZE] = [0u8; HEAP_SIZE];
static HEAP_NEXT: AtomicUsize = AtomicUsize::new(0);

/// Allocate `size` bytes tagged with `authority_id`.
/// Returns pointer to user data (after AllocTag header).
pub fn alloc_tagged(size: usize, authority_id: u64) -> *mut u8 {
    let total = AllocTag::SIZE + size;
    let align = 8usize;
    // CAS bump — safe in single-threaded no_std (Phase 1)
    let current = HEAP_NEXT.load(Ordering::Relaxed);
    let aligned = align_up(current, align);
    let next = aligned + total;
    if next > HEAP_SIZE {
        return null_mut(); // OOM
    }
    HEAP_NEXT.store(next, Ordering::Relaxed);
    // SAFETY: single-threaded kernel context (Phase 1)
    let base = unsafe { HEAP.as_mut_ptr().add(aligned) };
    // Write AllocTag header
    let tag = AllocTag::new(authority_id, current_tick(), size as u32);
    unsafe { core::ptr::write(base as *mut AllocTag, tag) };
    // Return pointer past tag
    unsafe { base.add(AllocTag::SIZE) }
}

/// Dealloc — verifies authority_id matches original tag, zeroes memory.
/// Phase 1: zero-only (bump doesn't reclaim). Phase 2: slab reclaim.
pub fn dealloc_tagged(ptr: *mut u8, authority_id: u64) {
    if ptr.is_null() { return; }
    // Read tag (just before ptr)
    let tag_ptr = unsafe { ptr.sub(AllocTag::SIZE) as *mut AllocTag };
    let tag = unsafe { &*tag_ptr };
    if !tag.is_valid() { return; } // corrupted tag — silent in Phase 1
    if tag.authority_id != authority_id { return; } // wrong owner
    // Zero user data (TEE hygiene)
    let size = tag.size as usize;
    unsafe { core::ptr::write_bytes(ptr, 0u8, size) };
    // Phase 2: reclaim slab slot
}

// ── Slab allocator (Phase 2 skeleton) ────────────────────────────────────────

/// Fixed-size slab classes (bytes).
#[derive(Clone, Copy, Debug)]
pub enum SlabClass { S8=8, S16=16, S32=32, S64=64, S128=128, S256=256, S512=512 }

impl SlabClass {
    pub fn for_size(size: usize) -> Option<SlabClass> {
        match size {
            0..=8   => Some(SlabClass::S8),
            9..=16  => Some(SlabClass::S16),
            17..=32 => Some(SlabClass::S32),
            33..=64 => Some(SlabClass::S64),
            65..=128 => Some(SlabClass::S128),
            129..=256 => Some(SlabClass::S256),
            257..=512 => Some(SlabClass::S512),
            _ => None, // fall back to bump for large allocs
        }
    }
}

// ── BumpConfig ────────────────────────────────────────────────────────────────

pub struct BumpConfig {
    pub heap_start: usize,
    pub heap_end:   usize,
}

impl BumpConfig {
    pub const TEE_DEFAULT: Self = Self {
        heap_start: 0x8000_0000,
        heap_end:   0x8001_0000, // 64 KB
    };
    pub const WASM_DEFAULT: Self = Self {
        heap_start: 0x0001_0000,
        heap_end:   0x0002_0000, // 64 KB WASM linear memory
    };
}

fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}
fn current_tick() -> u64 { 0 } // Phase 2: atd::time
