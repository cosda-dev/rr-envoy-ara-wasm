use alloc::string::String;

#[derive(Clone, Debug)]
pub struct TrustEdge {
    pub from: String,
    pub to: String,
    pub trust_value: f32,
}
