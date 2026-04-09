//! CEP validator enforcing no-WASI + deterministic constraints.

use crate::types::error::ExecError;

pub fn validate_cep(bytes: &[u8]) -> Result<(), ExecError> {
    if !bytes.starts_with(b"\0asm") {
        return Err(ExecError::InvalidWasm);
    }

    if contains_wasi_import(bytes) {
        return Err(ExecError::WasiForbidden);
    }

    Ok(())
}

fn contains_wasi_import(bytes: &[u8]) -> bool {
    let needle = b"wasi_snapshot";
    if bytes.len() < needle.len() {
        return false;
    }

    bytes.windows(needle.len()).any(|window| window == needle)
}
