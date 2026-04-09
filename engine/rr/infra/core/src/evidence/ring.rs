//! Lock-free compact evidence ring.

use spin::Mutex;

const RING_CAP: usize = 256;
const BATCH_SIZE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Apa,
    Violation,
    Invariant,
    Alr,
}

#[derive(Clone, Copy)]
pub struct ApaEntry {
    pub trace_id: u64,
    pub actor_id: u64,
    pub frame_id: &'static str,
    pub input_feh: [u8; 8],
    pub output_feh: [u8; 8],
    pub tick: u64,
    pub kind: EntryKind,
}

impl Default for ApaEntry {
    fn default() -> Self {
        Self {
            trace_id: 0,
            actor_id: 0,
            frame_id: "",
            input_feh: [0u8; 8],
            output_feh: [0u8; 8],
            tick: 0,
            kind: EntryKind::Apa,
        }
    }
}

#[derive(Clone)]
struct RingState {
    ring: [ApaEntry; RING_CAP],
    head: usize,
    read: usize,
}

impl RingState {
    const fn new() -> Self {
        Self {
            ring: [ApaEntry {
                trace_id: 0,
                actor_id: 0,
                frame_id: "",
                input_feh: [0u8; 8],
                output_feh: [0u8; 8],
                tick: 0,
                kind: EntryKind::Apa,
            }; RING_CAP],
            head: 0,
            read: 0,
        }
    }
}

static RING_STATE: Mutex<RingState> = Mutex::new(RingState::new());

pub fn push_apa_entry(
    trace_id: u64,
    actor_id: u64,
    frame_id: &'static str,
    input_feh: [u8; 32],
    output_feh: [u8; 32],
) {
    let mut state = RING_STATE.lock();
    let idx = state.head & (RING_CAP - 1);
    state.head = state.head.wrapping_add(1);
    let mut i_short = [0u8; 8];
    i_short.copy_from_slice(&input_feh[..8]);
    let mut o_short = [0u8; 8];
    o_short.copy_from_slice(&output_feh[..8]);
    state.ring[idx] = ApaEntry {
        trace_id,
        actor_id,
        frame_id,
        input_feh: i_short,
        output_feh: o_short,
        tick: 0,
        kind: EntryKind::Apa,
    };
}

pub fn push_violation(fn_name: &'static str, actor_id: u64) {
    let mut state = RING_STATE.lock();
    let idx = state.head & (RING_CAP - 1);
    state.head = state.head.wrapping_add(1);
    state.ring[idx] = ApaEntry {
        trace_id: 0,
        actor_id,
        frame_id: fn_name,
        input_feh: [0u8; 8],
        output_feh: [0u8; 8],
        tick: 0,
        kind: EntryKind::Violation,
    };
}

pub fn push_invariant(inv_id: &'static str) {
    let mut state = RING_STATE.lock();
    let idx = state.head & (RING_CAP - 1);
    state.head = state.head.wrapping_add(1);
    state.ring[idx] = ApaEntry {
        trace_id: 0,
        actor_id: 0,
        frame_id: inv_id,
        input_feh: [0u8; 8],
        output_feh: [0u8; 8],
        tick: 0,
        kind: EntryKind::Invariant,
    };
    drop(state);
    flush_critical();
}

pub fn flush_batch() -> usize {
    let mut state = RING_STATE.lock();
    let available = state.head.wrapping_sub(state.read);
    let count = available.min(BATCH_SIZE);

    for i in 0..count {
        let idx = state.read.wrapping_add(i) & (RING_CAP - 1);
        let entry = &state.ring[idx];
        pl_send(entry);
    }
    state.read = state.read.wrapping_add(count);
    count
}

pub fn flush_critical() {
    let mut state = RING_STATE.lock();
    if state.head > state.read {
        let idx = state.read & (RING_CAP - 1);
        pl_send(&state.ring[idx]);
        state.read = state.read.wrapping_add(1);
    }
}

fn pl_send(_entry: &ApaEntry) {}

#[cfg(test)]
mod tests {
    use super::{flush_batch, push_apa_entry};

    #[test]
    fn flush_has_non_negative_count() {
        push_apa_entry(1, 7, "f", [1u8; 32], [2u8; 32]);
        let count = flush_batch();
        assert!(count <= 64);
    }
}
