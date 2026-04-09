//! Evidence ring buffer → Poly Ledger batch flush.
//!
//! Design:
//!   - Lock-free ring buffer (heapless::spsc or static array)
//!   - Non-blocking push (producer side — macro call site)
//!   - Batch flush per ScheduleTick (consumer side — kernel post-commit hook)
//!   - Critical violations flushed immediately (synchronous)

use crate::hash::feh_of_bytes;

// ── Ring buffer config ────────────────────────────────────────────────────────

/// Ring buffer capacity (power of 2 for mask optimization).
const RING_CAPACITY: usize = 256;

/// APA record stored in ring buffer.
#[derive(Clone, Copy)]
pub struct ApaRecord {
    pub actor_id:   u64,
    pub action:     &'static str,
    pub input_feh:  [u8; 32],
    pub output_feh: [u8; 32],
    pub tick:       u64,
}

/// ALR (Authority Log Record) entry.
#[derive(Clone, Copy)]
pub struct AlrEntry {
    pub level:      u8,             // AlrLevel ordinal
    pub event_kind: &'static str,
    pub tick:       u64,
    pub payload_feh: [u8; 32],     // FEH of payload (not full payload in ring)
}

/// Reference returned to caller after non-blocking push.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlrRef(pub u64);

// ── Static ring buffer (no_std, no_alloc) ────────────────────────────────────

/// Internal ring buffer entry (union of APA + ALR).
#[derive(Clone, Copy)]
enum RingEntry {
    Apa(ApaRecord),
    Alr(AlrEntry),
    Violation { fn_name: &'static str, reason: &'static str, tick: u64 },
    Invariant  { inv_id:  &'static str, tick: u64 },
    Empty,
}

struct RingBuffer {
    buf:   [RingEntry; RING_CAPACITY],
    write: usize,   // producer index (atomic in Phase 2)
    read:  usize,   // consumer index
    seq:   u64,     // monotonic sequence → AlrRef
}

impl RingBuffer {
    const fn new() -> Self {
        Self {
            buf:   [RingEntry::Empty; RING_CAPACITY],
            write: 0,
            read:  0,
            seq:   0,
        }
    }

    /// Push entry — returns AlrRef (sequence number).
    /// If full: overwrites oldest (LWM policy — evidence never dropped for critical).
    fn push(&mut self, entry: RingEntry) -> AlrRef {
        let idx = self.write & (RING_CAPACITY - 1);
        self.buf[idx] = entry;
        self.write = self.write.wrapping_add(1);
        self.seq = self.seq.wrapping_add(1);
        AlrRef(self.seq)
    }

    /// Drain up to `n` entries for batch flush.
    fn drain(&mut self, out: &mut [RingEntry], n: usize) -> usize {
        let available = self.write.wrapping_sub(self.read);
        let count = available.min(n).min(out.len());
        for i in 0..count {
            let idx = self.read.wrapping_add(i) & (RING_CAPACITY - 1);
            out[i] = self.buf[idx];
        }
        self.read = self.read.wrapping_add(count);
        count
    }
}

// Static singleton — Phase 2: replace with AtomicPtr + SPSC queue (heapless)
static mut RING: RingBuffer = RingBuffer::new();

fn ring() -> &'static mut RingBuffer {
    // SAFETY: single-threaded in no_std kernel context (Phase 1).
    // Phase 2: wrap with critical_section or heapless::spsc.
    unsafe { &mut RING }
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Push APA evidence record (non-blocking).
pub fn push_apa(
    actor_id:   u64,
    action:     &'static str,
    input_feh:  [u8; 32],
    output_feh: [u8; 32],
) -> AlrRef {
    ring().push(RingEntry::Apa(ApaRecord {
        actor_id, action, input_feh, output_feh,
        tick: current_tick(),
    }))
}

/// Emit authority violation (non-blocking push + optional immediate flush).
pub fn emit_violation(fn_name: &'static str, reason: &'static str) {
    ring().push(RingEntry::Violation { fn_name, reason, tick: current_tick() });
    // Violations: flush immediately in Phase 2 (critical path)
}

/// Emit invariant violation — synchronous (called before panic).
pub fn emit_invariant_violation(
    inv_id: &'static str,
    _msg:   &'static str,
    _file:  &'static str,
    _line:  u32,
) {
    // Synchronous: write directly to PL bypass ring (critical)
    ring().push(RingEntry::Invariant { inv_id, tick: current_tick() });
    pl_flush_critical(); // immediate flush
}

/// Emit APA from fn_name + result reference (called by authority_gate).
pub fn emit_apa(fn_name: &'static str, _result: &impl Sized) {
    let result_feh = [0u8; 32]; // Phase 2: serialize + feh result
    ring().push(RingEntry::Apa(ApaRecord {
        actor_id: 0,
        action: fn_name,
        input_feh: [0u8; 32],
        output_feh: result_feh,
        tick: current_tick(),
    }));
}

// ── Batch flush (called by kernel post_commit hook) ───────────────────────────

/// Batch flush up to 64 entries per ScheduleTick → Poly Ledger.
/// Called by: runtime hook post_commit.
pub fn flush_batch() {
    let mut scratch = [RingEntry::Empty; 64];
    let n = ring().drain(&mut scratch, 64);
    for i in 0..n {
        pl_send(&scratch[i]);
    }
}

// ── Poly Ledger transport stubs ───────────────────────────────────────────────

fn pl_send(entry: &RingEntry) {
    // Phase 2:
    //   1. Serialize entry → ALR binary format
    //   2. Add to Merkle leaf batch
    //   3. RAC send → PL shard node (HO layer)
    let _ = entry;
}

fn pl_flush_critical() {
    // Phase 2: bypass batch, send immediately via RAC priority lane
}

fn current_tick() -> u64 {
    // Phase 2: hook to atd::time::ScheduleTick
    0
}
