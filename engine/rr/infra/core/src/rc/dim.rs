//! rc/dim.rs — DIM (Data ID Matrix) snapshot builder.
//! Captures execution context before execute_logic runs.

use core::sync::atomic::{AtomicU64, Ordering};

/// DIM Core — immutable identity snapshot (pre-execution).
#[derive(Debug, Clone, Copy)]
pub struct DimCore {
    pub snapshot_id: u64,
    pub actor_id: u64,
    pub dna_hash: [u8; 8], // first 8 bytes of FEH(dna_id)
    pub tick: u64,
}

/// DIM Overlay — authority + input context.
#[derive(Debug, Clone, Copy)]
pub struct DimOverlay {
    pub input_feh: [u8; 32],
    pub astc_level: u8,
    pub astc_weight_x100: u8,
    pub nonce: [u8; 8], // first 8 of astc.nonce
}

/// DIM Delta — filled after execute_logic returns.
#[derive(Debug, Clone, Copy, Default)]
pub struct DimDelta {
    pub output_feh: [u8; 32],
    pub energy_ticks: u64,
    pub exit_code: u8,
}

/// Full DIM snapshot.
#[derive(Debug, Clone, Copy)]
pub struct DimSnapshot {
    pub core: DimCore,
    pub overlay: DimOverlay,
    pub delta: DimDelta,
    pub delta_ready: bool,
    pub snap_hash: [u8; 8], // compact hash for PL reference
}

static SNAP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Build DIM snapshot (pre-execute).
pub fn build_dim(
    actor_id: u64,
    astc_level: u8,
    weight_x100: u8,
    nonce: &[u8; 16],
    input_feh: [u8; 32],
    dna_id: &str,
    tick: u64,
) -> DimSnapshot {
    let sid = SNAP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dna_bytes = dna_id.as_bytes();
    let mut dna_hash = [0u8; 8];
    for (i, &b) in dna_bytes.iter().take(8).enumerate() {
        dna_hash[i] = b;
    }
    let mut nonce8 = [0u8; 8];
    nonce8.copy_from_slice(&nonce[..8]);
    // snap_hash = XOR-fold(sid || actor_id || input_feh[0..8])
    let mut snap_hash = [0u8; 8];
    for (i, &b) in sid.to_le_bytes().iter().enumerate() {
        snap_hash[i] ^= b;
    }
    for (i, &b) in actor_id.to_le_bytes().iter().enumerate() {
        snap_hash[i] ^= b;
    }
    for (i, &b) in input_feh[..8].iter().enumerate() {
        snap_hash[i] ^= b;
    }
    DimSnapshot {
        core: DimCore {
            snapshot_id: sid,
            actor_id,
            dna_hash,
            tick,
        },
        overlay: DimOverlay {
            input_feh,
            astc_level,
            astc_weight_x100: weight_x100,
            nonce: nonce8,
        },
        delta: DimDelta::default(),
        delta_ready: false,
        snap_hash,
    }
}

/// Fill delta after execute_logic returns.
pub fn fill_delta(snap: &mut DimSnapshot, output_feh: [u8; 32], energy: u64, exit: u8) {
    snap.delta = DimDelta {
        output_feh,
        energy_ticks: energy,
        exit_code: exit,
    };
    snap.delta_ready = true;
}
