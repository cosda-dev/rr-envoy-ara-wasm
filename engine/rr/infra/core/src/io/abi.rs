//! io/abi.rs — ABI binary packet framing (IPO-pass Phase 1).

/// ABI packet header (fixed 32 bytes, little-endian).
#[derive(Debug, Clone, Copy)]
pub struct AbiHeader {
    pub magic: u32, // 0xAB_1D_00_01
    pub version: u8,
    pub actor_level: u8,
    pub payload_len: u16,
    pub dna_hash: [u8; 8],
    pub astc_tick: u64,
    pub nonce: [u8; 8],
}

impl AbiHeader {
    pub const MAGIC: u32 = 0xAB_1D_00_01;
    pub const SIZE: usize = 32;

    pub fn is_valid(&self) -> bool {
        self.magic == Self::MAGIC && self.version == 1
    }
}

/// Encode: prefix ABI header to payload slice.
/// Returns bytes written into `out` (header + payload).
pub fn encode(header: &AbiHeader, payload: &[u8], out: &mut [u8]) -> usize {
    let total = AbiHeader::SIZE + payload.len();
    if out.len() < total {
        return 0;
    }

    out[0..4].copy_from_slice(&header.magic.to_le_bytes());
    out[4] = header.version;
    out[5] = header.actor_level;
    out[6..8].copy_from_slice(&header.payload_len.to_le_bytes());
    out[8..16].copy_from_slice(&header.dna_hash);
    out[16..24].copy_from_slice(&header.astc_tick.to_le_bytes());
    out[24..32].copy_from_slice(&header.nonce);

    out[AbiHeader::SIZE..total].copy_from_slice(payload);
    total
}

/// Decode: read ABI header from buffer.
pub fn decode_header(buf: &[u8]) -> Option<(AbiHeader, &[u8])> {
    if buf.len() < AbiHeader::SIZE {
        return None;
    }

    let magic = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
    let version = buf[4];
    let actor_level = buf[5];
    let payload_len = u16::from_le_bytes([buf[6], buf[7]]);
    let mut dna_hash = [0u8; 8];
    dna_hash.copy_from_slice(&buf[8..16]);
    let astc_tick = u64::from_le_bytes([
        buf[16], buf[17], buf[18], buf[19], buf[20], buf[21], buf[22], buf[23],
    ]);
    let mut nonce = [0u8; 8];
    nonce.copy_from_slice(&buf[24..32]);

    let hdr = AbiHeader {
        magic,
        version,
        actor_level,
        payload_len,
        dna_hash,
        astc_tick,
        nonce,
    };

    if !hdr.is_valid() {
        return None;
    }
    Some((hdr, &buf[AbiHeader::SIZE..]))
}
