//! ARA — Actor Right Actions (64-bit bitmask).

#[repr(u64)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ArAction {
    View = 1 << 0,
    Write = 1 << 1,
    Exec = 1 << 2,
    Seal = 1 << 3,
    Delete = 1 << 4,
    Trade = 1 << 5,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct AraToken {
    pub actor_qid: u64,
    pub actions: u64,
    pub expires_at: u64,
    pub scope_hash: [u8; 32],
}

impl AraToken {
    pub fn has(&self, action: ArAction) -> bool {
        self.actions & (action as u64) != 0
    }
}
