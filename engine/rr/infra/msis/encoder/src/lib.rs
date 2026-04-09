#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod codec;
mod error;
mod types;

pub use codec::{decode_program, encode_program};
pub use error::{EncodeError, Result};
pub use types::{DecodedProgram, EncodedProgram, MSIS_EXEC_IR_VERSION};
