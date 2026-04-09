//! Mint APA bundle and emit compact entry to evidence ring.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::evidence::ring::push_apa_entry;

static TRACE_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy)]
pub struct ApaBundle {
    pub trace_id: u64,
    pub actor_id: u64,
    pub rc_frame_id: &'static str,
    pub input_feh: [u8; 32],
    pub output_feh: [u8; 32],
    pub energy: u64,
    pub tick: u64,
    pub chain_root: [u8; 32],
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Copy)]
pub struct PlAnchor {
    pub trace_id: u64,
    pub chain_root: [u8; 32],
}

pub fn mint_and_emit(
    actor_id: u64,
    frame_id: &'static str,
    input_feh: [u8; 32],
    output_feh: [u8; 32],
    energy_ticks: u64,
    tick: u64,
) -> (ApaBundle, PlAnchor) {
    let trace_id = TRACE_SEQ.fetch_add(1, Ordering::Relaxed);

    let mut chain_root = [0u8; 32];
    for i in 0..32 {
        chain_root[i] = input_feh[i] ^ output_feh[i];
    }
    for (i, &b) in trace_id.to_le_bytes().iter().enumerate() {
        chain_root[i] ^= b;
    }

    let bundle = ApaBundle {
        trace_id,
        actor_id,
        rc_frame_id: frame_id,
        input_feh,
        output_feh,
        energy: energy_ticks,
        tick,
        chain_root,
        signature: [0u8; 64],
    };
    push_apa_entry(trace_id, actor_id, frame_id, input_feh, output_feh);

    let anchor = PlAnchor {
        trace_id,
        chain_root,
    };
    (bundle, anchor)
}
