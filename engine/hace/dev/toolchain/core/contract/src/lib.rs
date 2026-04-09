use anyhow::Result;

#[derive(Clone, Debug)]
pub struct ZeProof {
    pub proof_hash: [u8; 32],
}

#[derive(Clone, Debug)]
pub struct AlrEntry {
    pub output: Vec<u8>,
    pub ze_proof: ZeProof,
    pub dim_hash: [u8; 32],
    pub ruleset_hash: [u8; 32],
}

pub trait EngineIPO {
    type Input;
    type Output;
    fn input(&self) -> &Self::Input;
    fn process(&mut self) -> Result<Self::Output>;
}

pub trait EnginePEG {
    fn port(&self) -> &'static str;
    fn execute(&mut self) -> Result<()>;
    fn gate(&self) -> Result<()>;
}

pub trait RequiresDIM {
    fn dim_hash(&self) -> [u8; 32];
}

pub trait RequiresRuleset {
    fn ruleset_hash(&self) -> [u8; 32];
}

pub trait RequiresAuthority {
    fn validate_authority(&self) -> Result<()>;
}

pub trait ProducesEvidence {
    fn generate_ze(&self) -> Result<ZeProof>;
}

pub trait ProducesALR {
    type Output;
    fn to_alr(self, output: Self::Output, ze: ZeProof) -> Result<AlrEntry>;
}

pub trait EngineContract:
    EngineIPO
    + EnginePEG
    + RequiresDIM
    + RequiresRuleset
    + RequiresAuthority
    + ProducesEvidence
    + ProducesALR<Output = <Self as EngineIPO>::Output>
{
    fn contract_id() -> &'static str {
        "SMF://rr.engine.contract.v1"
    }
}

impl<T> EngineContract for T where
    T: EngineIPO
        + EnginePEG
        + RequiresDIM
        + RequiresRuleset
        + RequiresAuthority
        + ProducesEvidence
        + ProducesALR<Output = <T as EngineIPO>::Output>
{
}

#[macro_export]
macro_rules! enforce_engine_contract {
    ($t:ty) => {
        const _: fn() = || {
            fn assert_impl<T: $crate::EngineContract>() {}
            assert_impl::<$t>();
        };
    };
}
