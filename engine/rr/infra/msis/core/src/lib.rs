#![no_std]
#![forbid(unsafe_code)]

pub mod cost;
pub mod instruction;
pub mod op;
pub mod table;
pub mod types;
pub mod validator;

pub use cost::{estimate_critical_path_latency, total_energy_tick};
pub use instruction::MsisInstruction;
pub use op::MsisOp;
pub use table::{lookup_spec, OpSpec};
pub use types::MsisType;
pub use validator::{verify_instruction, verify_program, VerifyError, VerifyPolicy};
