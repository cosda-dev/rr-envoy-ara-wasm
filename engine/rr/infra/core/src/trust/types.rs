use alloc::string::String;

pub type ActorId = String;

#[derive(Clone, Debug)]
pub struct TrustNode {
    pub actor_id: ActorId,
}

#[derive(Clone, Debug)]
pub struct TrustEdge {
    pub from: ActorId,
    pub to: ActorId,
    pub weight: f32,
    pub last_update: u64,
}
