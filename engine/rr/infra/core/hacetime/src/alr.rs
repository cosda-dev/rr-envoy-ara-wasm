//! ALR adapter for hacetime runtime.

#[cfg(feature = "std")]
use rr_infra_alr_core::{Alr, AlrBuilder, Astc};
#[cfg(feature = "std")]
use rr_infra_dag_core::build_from_hasi;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExecutionHash(pub [u8; 32]);

pub trait AlrEmitter {
    fn emit(&mut self, exec: ExecutionHash) -> AlrRef;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AlrRef(pub u64);

#[cfg(feature = "std")]
pub fn build_alr(
    input: &[u8],
    output: &[u8],
    artifacts: &[Vec<u8>],
    energy_used: u64,
    astc: Astc,
) -> Result<Alr, ()> {
    let dag = build_from_hasi(input, output, artifacts);
    AlrBuilder {
        dag: &dag,
        output,
        artifacts,
        energy_used,
        astc,
    }
    .build()
    .map_err(|_| ())
}
