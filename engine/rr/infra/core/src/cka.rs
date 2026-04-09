#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExecutionEnvelopeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExecutionEnvelope {
    pub id: ExecutionEnvelopeId,
}

pub trait CkaAdapter {
    fn bind(&self) -> ExecutionEnvelope;
}

pub mod adapter;

pub use adapter::{execute_via_cka, CkaError, CkaRequest, CkaResponse};
