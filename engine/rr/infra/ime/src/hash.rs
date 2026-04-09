/// Build deterministic 32-byte FEH-like digest from IME intent keys.
///
/// This is a compact no_std hash helper (FNV-1a + deterministic mixing),
/// suitable for routing/cache keys in IME planner.
pub fn feh32(parts: &[&[u8]]) -> [u8; 32] {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    fn fnv64(seed: u64, input: &[u8]) -> u64 {
        let mut state = seed;
        for &b in input {
            state ^= u64::from(b);
            state = state.wrapping_mul(FNV_PRIME);
        }
        state
    }

    let mut lanes = [FNV_OFFSET; 4];
    for (idx, part) in parts.iter().enumerate() {
        let lane = idx % 4;
        lanes[lane] = fnv64(lanes[lane] ^ (idx as u64), part);
    }

    let mut out = [0u8; 32];
    for (i, lane) in lanes.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&lane.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::feh32;

    #[test]
    fn hash_is_deterministic() {
        let a = feh32(&[b"rfn", b"actor", b"io"]);
        let b = feh32(&[b"rfn", b"actor", b"io"]);
        let c = feh32(&[b"rfn2", b"actor", b"io"]);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
