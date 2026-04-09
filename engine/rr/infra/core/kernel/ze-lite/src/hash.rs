use alloc::vec::Vec;

pub type Hash32 = [u8; 32];

pub trait HashEngine {
    fn hash(&self, data: &[u8]) -> Hash32;
    fn hash_concat(&self, parts: &[&[u8]]) -> Hash32;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DeterministicHashEngine;

impl DeterministicHashEngine {
    pub fn hash_bytes(bytes: &[u8]) -> Hash32 {
        let mut lanes = [
            0x243f_6a88u32,
            0x85a3_08d3,
            0x1319_8a2e,
            0x0370_7344,
            0xa409_3822,
            0x299f_31d0,
            0x082e_fa98,
            0xec4e_6c89,
        ];

        for (index, byte) in bytes.iter().copied().enumerate() {
            let lane = index & 7;
            let value = (byte as u32) | (((index as u32) & 0xff) << 8);
            lanes[lane] = lanes[lane]
                .wrapping_mul(16_777_619)
                .wrapping_add(value)
                .rotate_left(((index + lane) % 31 + 1) as u32);
            let peer = (lane + 3) & 7;
            lanes[peer] ^= lanes[lane].wrapping_add(value.rotate_left((lane + 1) as u32));
        }

        let mut out = [0u8; 32];
        for (index, lane) in lanes.iter().enumerate() {
            out[index * 4..index * 4 + 4].copy_from_slice(&lane.to_le_bytes());
        }
        out
    }

    pub fn hash_parts(parts: &[&[u8]]) -> Hash32 {
        let mut bytes = Vec::new();
        for part in parts {
            bytes.extend_from_slice(part);
            bytes.push(0xff);
        }
        Self::hash_bytes(&bytes)
    }
}

impl HashEngine for DeterministicHashEngine {
    fn hash(&self, data: &[u8]) -> Hash32 {
        Self::hash_bytes(data)
    }

    fn hash_concat(&self, parts: &[&[u8]]) -> Hash32 {
        Self::hash_parts(parts)
    }
}

pub fn all_zero(hash: &Hash32) -> bool {
    hash.iter().all(|byte| *byte == 0)
}
