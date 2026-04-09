use rr_ze_lite::{DeterministicHashEngine, Hash32};

use crate::types::ProofBundle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZePublicInputs {
    pub input_hash: Hash32,
    pub output_hash: Hash32,
    pub fah: Hash32,
}

pub fn to_ze_public_inputs(bundle: &ProofBundle, fah: Hash32) -> ZePublicInputs {
    ZePublicInputs {
        input_hash: bundle.public_input_hash,
        output_hash: bundle.trace_hash,
        fah,
    }
}

pub fn to_ze_circuit_statement(bundle: &ProofBundle) -> Hash32 {
    DeterministicHashEngine::hash_parts(&[
        &bundle.ir_hash,
        &bundle.constraint_set_hash,
        &bundle.solver_hash,
        &bundle.trace_hash,
    ])
}

#[cfg(test)]
mod tests {
    use super::{to_ze_circuit_statement, to_ze_public_inputs};
    use crate::types::ProofBundle;

    #[test]
    fn ze_mapping_is_deterministic() {
        let bundle = ProofBundle {
            ir_hash: [1; 32],
            constraint_set_hash: [2; 32],
            solver_hash: [3; 32],
            trace_hash: [4; 32],
            public_input_hash: [5; 32],
        };

        let a = to_ze_circuit_statement(&bundle);
        let b = to_ze_circuit_statement(&bundle);
        assert_eq!(a, b);

        let ze_inputs = to_ze_public_inputs(&bundle, [7; 32]);
        assert_eq!(ze_inputs.input_hash, [5; 32]);
        assert_eq!(ze_inputs.output_hash, [4; 32]);
        assert_eq!(ze_inputs.fah, [7; 32]);
    }
}
