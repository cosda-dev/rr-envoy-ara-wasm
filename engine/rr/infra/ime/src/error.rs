use rr_infra_dna::AgmeImeViolation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImeError {
    UnknownIme,
    TargetNotFound,
    UnauthorizedRfn,
    UnauthorizedActor,
    Agme(AgmeImeViolation),
}
