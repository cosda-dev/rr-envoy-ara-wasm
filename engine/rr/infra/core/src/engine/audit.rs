//! audit.rs — audit logic for rr-infra engine contract compliance.

use alloc::vec::Vec;

use super::contract::{EngineContract, EngineContractError, EngineType, ExecutionMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditCode {
    ContractOk,
    ContractInvalid,
    MissingDim,
    MissingRc,
    MissingHacetime,
    MissingCesi,
    MissingZe,
    MissingAlr,
    EmptySchema,
    RuntimePassMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuditFinding {
    pub code: AuditCode,
    pub severity: AuditSeverity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditReport {
    pub findings: Vec<AuditFinding>,
    pub score: u8,
    pub compliant: bool,
}

fn push_error(findings: &mut Vec<AuditFinding>, code: AuditCode) {
    findings.push(AuditFinding {
        code,
        severity: AuditSeverity::Error,
    });
}

fn push_warn(findings: &mut Vec<AuditFinding>, code: AuditCode) {
    findings.push(AuditFinding {
        code,
        severity: AuditSeverity::Warning,
    });
}

pub fn audit_contract(contract: &EngineContract<'_>) -> AuditReport {
    let mut findings = Vec::new();

    match contract.validate() {
        Ok(()) => findings.push(AuditFinding {
            code: AuditCode::ContractOk,
            severity: AuditSeverity::Info,
        }),
        Err(e) => {
            findings.push(AuditFinding {
                code: AuditCode::ContractInvalid,
                severity: AuditSeverity::Error,
            });
            map_contract_error(&mut findings, e);
        }
    }

    if contract.input_schema.is_empty() || contract.output_schema.is_empty() {
        push_error(&mut findings, AuditCode::EmptySchema);
    }

    if contract.execution_mode == ExecutionMode::Pass {
        push_warn(&mut findings, AuditCode::RuntimePassMode);
    }

    let error_count = findings
        .iter()
        .filter(|f| f.severity == AuditSeverity::Error)
        .count() as u8;
    let warning_count = findings
        .iter()
        .filter(|f| f.severity == AuditSeverity::Warning)
        .count() as u8;

    // Deterministic score: errors penalize stronger than warnings.
    let score = 100u8
        .saturating_sub(error_count.saturating_mul(20))
        .saturating_sub(warning_count.saturating_mul(5));

    AuditReport {
        findings,
        score,
        compliant: error_count == 0,
    }
}

fn map_contract_error(findings: &mut Vec<AuditFinding>, err: EngineContractError) {
    match err {
        EngineContractError::EmptyEngineId
        | EngineContractError::EmptyInputSchema
        | EngineContractError::EmptyOutputSchema => push_error(findings, AuditCode::EmptySchema),
        EngineContractError::MissingDimBinding => push_error(findings, AuditCode::MissingDim),
        EngineContractError::MissingRcBinding => push_error(findings, AuditCode::MissingRc),
        EngineContractError::MissingHacetimeBinding => {
            push_error(findings, AuditCode::MissingHacetime)
        }
        EngineContractError::MissingCesiBinding => push_error(findings, AuditCode::MissingCesi),
        EngineContractError::MissingZeBinding => push_error(findings, AuditCode::MissingZe),
        EngineContractError::MissingAlrBinding => push_error(findings, AuditCode::MissingAlr),
    }
}

pub fn minimum_score_by_engine(engine_type: EngineType) -> u8 {
    match engine_type {
        EngineType::Artifact => 95,
        EngineType::Me => 90,
        EngineType::Ape => 85,
    }
}

pub fn is_release_ready(contract: &EngineContract<'_>) -> bool {
    let report = audit_contract(contract);
    report.compliant && report.score >= minimum_score_by_engine(contract.engine_type)
}
