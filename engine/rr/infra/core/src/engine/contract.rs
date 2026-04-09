//! contract.rs — EngineContract v1.0 (enforceable core form).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineType {
    Me,
    Ape,
    Artifact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    Wasm,
    Native,
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineContextBinding {
    pub dim_required: bool,
    pub rc_binding_required: bool,
    pub ze_required: bool,
    pub alr_required: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineExecutionBinding {
    pub requires_hacetime: bool,
    pub requires_cesi: bool,
    pub requires_ze: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineContract<'a> {
    pub engine_id: &'a str,
    pub engine_type: EngineType,
    pub execution_mode: ExecutionMode,
    pub input_schema: &'a str,
    pub output_schema: &'a str,
    pub context: EngineContextBinding,
    pub execution: EngineExecutionBinding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineContractError {
    EmptyEngineId,
    EmptyInputSchema,
    EmptyOutputSchema,
    MissingDimBinding,
    MissingRcBinding,
    MissingHacetimeBinding,
    MissingCesiBinding,
    MissingZeBinding,
    MissingAlrBinding,
}

impl<'a> EngineContract<'a> {
    pub fn validate(&self) -> Result<(), EngineContractError> {
        if self.engine_id.is_empty() {
            return Err(EngineContractError::EmptyEngineId);
        }
        if self.input_schema.is_empty() {
            return Err(EngineContractError::EmptyInputSchema);
        }
        if self.output_schema.is_empty() {
            return Err(EngineContractError::EmptyOutputSchema);
        }

        if !self.context.dim_required {
            return Err(EngineContractError::MissingDimBinding);
        }
        if !self.context.rc_binding_required {
            return Err(EngineContractError::MissingRcBinding);
        }
        if !self.context.ze_required {
            return Err(EngineContractError::MissingZeBinding);
        }
        if !self.context.alr_required {
            return Err(EngineContractError::MissingAlrBinding);
        }

        if !self.execution.requires_hacetime {
            return Err(EngineContractError::MissingHacetimeBinding);
        }
        if !self.execution.requires_cesi {
            return Err(EngineContractError::MissingCesiBinding);
        }
        if !self.execution.requires_ze {
            return Err(EngineContractError::MissingZeBinding);
        }

        Ok(())
    }
}
