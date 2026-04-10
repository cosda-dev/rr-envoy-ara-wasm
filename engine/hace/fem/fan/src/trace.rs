use crate::types::Provider;

pub fn compute_trace_hash(providers: &[Provider], selected_idx: usize, best_score: u128) -> [u8; 32] {
    let mut h: u64 = 0x9E3779B97F4A7C15;

    let mut i = 0usize;
    while i < providers.len() {
        let p = &providers[i];
        let mut j = 0usize;
        while j < 16 {
            h ^= p.pfid[j] as u64;
            h = h.rotate_left(5);
            j += 1;
        }
        h ^= p.latency;
        h ^= p.fee;
        h ^= p.reliability;
        i += 1;
    }

    h ^= selected_idx as u64;
    h ^= best_score as u64;

    let mut out = [0u8; 32];
    out[..8].copy_from_slice(&h.to_le_bytes());
    out
}
