use crate::apr::types::Apo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApoLink {
    pub prev: [u8; 32],
    pub curr: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApoChainState {
    pub last_apo: [u8; 32],
    pub height: u64,
}

impl ApoChainState {
    pub fn new(genesis: [u8; 32]) -> Self {
        Self {
            last_apo: genesis,
            height: 0,
        }
    }

    pub fn append(&mut self, apo_id: [u8; 32]) -> ApoLink {
        let link = ApoLink {
            prev: self.last_apo,
            curr: apo_id,
        };
        self.last_apo = apo_id;
        self.height = self.height.saturating_add(1);
        link
    }
}

pub fn verify_chain(chain: &[Apo]) -> bool {
    for i in 1..chain.len() {
        if chain[i].header.prev_apo_id != chain[i - 1].header.apo_id {
            return false;
        }
    }
    true
}
