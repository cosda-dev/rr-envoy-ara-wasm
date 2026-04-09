//! validate.rs — runtime-enforceable engine contract logic.

use alloc::vec::Vec;

use crate::orch::{AlrEntry, OrchError, ZeProof};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineValidateError {
    AuthorityRejected,
    PegExecuteFailed,
    PegGateFailed,
    IpoProcessFailed,
    ZeGenerateFailed,
    AlrBuildFailed,
}

pub trait EngineIpo {
    type Input;
    type Output;

    fn input(&self) -> &Self::Input;
    fn process(&mut self) -> Result<Self::Output, EngineValidateError>;
}

pub trait EnginePeg {
    fn port(&self) -> &'static str;
    fn execute(&mut self) -> Result<(), EngineValidateError>;
    fn gate(&self) -> Result<(), EngineValidateError>;
}

pub trait RequiresDim {
    fn dim_hash(&self) -> [u8; 32];
}

pub trait RequiresRuleset {
    fn ruleset_hash(&self) -> [u8; 32];
}

pub trait RequiresAuthority {
    fn validate_authority(&self) -> Result<(), EngineValidateError>;
}

pub trait ProducesEvidence {
    fn generate_ze(&self) -> Result<ZeProof, EngineValidateError>;
}

pub trait ProducesAlr {
    type ProcessOutput;

    fn to_alr(
        self,
        output: Self::ProcessOutput,
        ze: ZeProof,
    ) -> Result<AlrEntry, EngineValidateError>;
}

/// Compile-time super-trait for enforceable engine execution.
pub trait EngineContractRuntime:
    EngineIpo
    + EnginePeg
    + RequiresDim
    + RequiresRuleset
    + RequiresAuthority
    + ProducesEvidence
    + ProducesAlr<ProcessOutput = <Self as EngineIpo>::Output>
{
}

impl<T> EngineContractRuntime for T
where
    T: EngineIpo
        + EnginePeg
        + RequiresDim
        + RequiresRuleset
        + RequiresAuthority
        + ProducesEvidence
        + ProducesAlr<ProcessOutput = <T as EngineIpo>::Output>,
{
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateStage {
    Authority,
    PegExecute,
    PegGate,
    IpoProcess,
    Evidence,
    Alr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValidateEvent {
    pub stage: ValidateStage,
    pub ok: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidateReport {
    pub events: Vec<ValidateEvent>,
    pub success: bool,
}

/// Execute engine under mandatory contract gates.
pub fn execute_engine<E>(mut engine: E) -> Result<(AlrEntry, ValidateReport), EngineValidateError>
where
    E: EngineContractRuntime,
{
    let mut events = Vec::new();

    if engine.validate_authority().is_err() {
        events.push(ValidateEvent {
            stage: ValidateStage::Authority,
            ok: false,
        });
        return Err(EngineValidateError::AuthorityRejected);
    }
    events.push(ValidateEvent {
        stage: ValidateStage::Authority,
        ok: true,
    });

    if engine.execute().is_err() {
        events.push(ValidateEvent {
            stage: ValidateStage::PegExecute,
            ok: false,
        });
        return Err(EngineValidateError::PegExecuteFailed);
    }
    events.push(ValidateEvent {
        stage: ValidateStage::PegExecute,
        ok: true,
    });

    if engine.gate().is_err() {
        events.push(ValidateEvent {
            stage: ValidateStage::PegGate,
            ok: false,
        });
        return Err(EngineValidateError::PegGateFailed);
    }
    events.push(ValidateEvent {
        stage: ValidateStage::PegGate,
        ok: true,
    });

    let output = match engine.process() {
        Ok(out) => {
            events.push(ValidateEvent {
                stage: ValidateStage::IpoProcess,
                ok: true,
            });
            out
        }
        Err(_) => {
            events.push(ValidateEvent {
                stage: ValidateStage::IpoProcess,
                ok: false,
            });
            return Err(EngineValidateError::IpoProcessFailed);
        }
    };

    let ze = match engine.generate_ze() {
        Ok(ze) => {
            events.push(ValidateEvent {
                stage: ValidateStage::Evidence,
                ok: true,
            });
            ze
        }
        Err(_) => {
            events.push(ValidateEvent {
                stage: ValidateStage::Evidence,
                ok: false,
            });
            return Err(EngineValidateError::ZeGenerateFailed);
        }
    };

    match engine.to_alr(output, ze) {
        Ok(alr) => {
            events.push(ValidateEvent {
                stage: ValidateStage::Alr,
                ok: true,
            });
            Ok((
                alr,
                ValidateReport {
                    events,
                    success: true,
                },
            ))
        }
        Err(_) => {
            events.push(ValidateEvent {
                stage: ValidateStage::Alr,
                ok: false,
            });
            Err(EngineValidateError::AlrBuildFailed)
        }
    }
}

impl From<EngineValidateError> for OrchError {
    fn from(_value: EngineValidateError) -> Self {
        OrchError::ExecutionFailed
    }
}

#[macro_export]
macro_rules! enforce_engine_contract {
    ($t:ty) => {
        const _: fn() = || {
            fn assert_impl<T: $crate::engine::validate::EngineContractRuntime>() {}
            assert_impl::<$t>();
        };
    };
}
