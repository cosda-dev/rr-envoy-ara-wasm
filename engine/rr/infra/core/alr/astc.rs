#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Astc {
    pub authority: [u16; 4],
    pub spatial: [u16; 4],
    pub temporal: u64,
    pub context_hash: [u8; 32],
}

impl Astc {
    pub fn is_valid(&self) -> bool {
        let sum: u16 = self.authority.iter().copied().sum();
        sum <= 10_000 && self.temporal > 0 && self.context_hash != [0u8; 32]
    }
}

