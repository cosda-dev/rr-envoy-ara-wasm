use alloc::string::String;

#[derive(Clone, Debug)]
pub struct TrustNode {
    pub actor_id: String,
    pub base_weight: u32,
    pub reputation_score: f32,
    pub last_update_secs: u64,
}
