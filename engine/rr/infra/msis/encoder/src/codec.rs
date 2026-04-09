use alloc::vec::Vec;

use rr_infra_msis_core::{MsisInstruction, MsisOp, MsisType};
use rr_ze_lite::DeterministicHashEngine;

use crate::error::{EncodeError, Result};
use crate::types::{DecodedProgram, EncodedProgram, MSIS_EXEC_IR_VERSION};

const HEADER_SIZE: usize = 1 + 4;
const FOOTER_SIZE: usize = 32;
const MAX_INPUTS: u8 = 4;

pub fn encode_program(instructions: &[MsisInstruction]) -> Result<EncodedProgram> {
    if instructions.len() > u32::MAX as usize {
        return Err(EncodeError::TooManyInstructions);
    }

    let mut payload = Vec::with_capacity(HEADER_SIZE + instructions.len() * 24 + FOOTER_SIZE);
    payload.push(MSIS_EXEC_IR_VERSION);
    payload.extend_from_slice(&(instructions.len() as u32).to_le_bytes());

    for inst in instructions {
        if inst.input_count > MAX_INPUTS {
            return Err(EncodeError::InvalidInputCount);
        }

        payload.push(inst.op.code());
        payload.push(inst.input_count);

        let mut idx = 0usize;
        while idx < inst.input_count as usize {
            payload.extend_from_slice(&inst.inputs[idx].to_le_bytes());
            idx += 1;
        }

        payload.extend_from_slice(&inst.output.to_le_bytes());
        payload.push(inst.ty.code());
    }

    let checksum = DeterministicHashEngine::hash_bytes(payload.as_slice());
    payload.extend_from_slice(&checksum);

    Ok(EncodedProgram {
        bytes: payload,
        checksum,
        instruction_count: instructions.len() as u32,
    })
}

pub fn decode_program(binary: &[u8]) -> Result<DecodedProgram> {
    if binary.len() < HEADER_SIZE + FOOTER_SIZE {
        return Err(EncodeError::TruncatedBinary);
    }

    let version = binary[0];
    if version != MSIS_EXEC_IR_VERSION {
        return Err(EncodeError::InvalidVersion);
    }

    let mut count_bytes = [0u8; 4];
    count_bytes.copy_from_slice(&binary[1..5]);
    let instruction_count = u32::from_le_bytes(count_bytes) as usize;

    let payload_len = binary.len() - FOOTER_SIZE;
    let payload = &binary[..payload_len];
    let expected_checksum = DeterministicHashEngine::hash_bytes(payload);

    let mut checksum = [0u8; 32];
    checksum.copy_from_slice(&binary[payload_len..]);
    if checksum != expected_checksum {
        return Err(EncodeError::ChecksumMismatch);
    }

    let mut cursor = HEADER_SIZE;
    let mut instructions = Vec::with_capacity(instruction_count);

    let mut i = 0usize;
    while i < instruction_count {
        if cursor + 2 > payload_len {
            return Err(EncodeError::TruncatedBinary);
        }

        let op = MsisOp::from_code(binary[cursor]);
        if op == MsisOp::Unknown {
            return Err(EncodeError::InvalidOpCode);
        }
        cursor += 1;

        let input_count = binary[cursor];
        if input_count > MAX_INPUTS {
            return Err(EncodeError::InvalidInputCount);
        }
        cursor += 1;

        let mut inputs = [0u32; 4];
        let mut input_idx = 0usize;
        while input_idx < input_count as usize {
            if cursor + 4 > payload_len {
                return Err(EncodeError::TruncatedBinary);
            }
            let mut in_bytes = [0u8; 4];
            in_bytes.copy_from_slice(&binary[cursor..cursor + 4]);
            inputs[input_idx] = u32::from_le_bytes(in_bytes);
            cursor += 4;
            input_idx += 1;
        }

        if cursor + 5 > payload_len {
            return Err(EncodeError::TruncatedBinary);
        }

        let mut out_bytes = [0u8; 4];
        out_bytes.copy_from_slice(&binary[cursor..cursor + 4]);
        let output = u32::from_le_bytes(out_bytes);
        cursor += 4;

        let ty = MsisType::from_code(binary[cursor]);
        if ty == MsisType::Unknown {
            return Err(EncodeError::InvalidTypeId);
        }
        cursor += 1;

        instructions.push(MsisInstruction {
            id: (i + 1) as u32,
            op,
            input_count,
            inputs,
            output,
            ty,
        });

        i += 1;
    }

    if cursor != payload_len {
        return Err(EncodeError::TruncatedBinary);
    }

    Ok(DecodedProgram {
        version,
        instructions,
        checksum,
    })
}

#[cfg(test)]
mod tests {
    use rr_infra_msis_core::{MsisInstruction, MsisOp, MsisType};

    use super::{decode_program, encode_program};

    #[test]
    fn roundtrip_encode_decode() {
        let input = [
            MsisInstruction::new(1, MsisOp::Add, 2, [1, 2, 0, 0], 3, MsisType::I64),
            MsisInstruction::new(2, MsisOp::Hash, 1, [3, 0, 0, 0], 4, MsisType::Bytes),
        ];

        let encoded = encode_program(&input).expect("encode");
        let decoded = decode_program(&encoded.bytes).expect("decode");

        assert_eq!(decoded.instructions.len(), 2);
        assert_eq!(decoded.instructions[0].op, MsisOp::Add);
        assert_eq!(decoded.instructions[1].op, MsisOp::Hash);
        assert_eq!(decoded.checksum, encoded.checksum);
    }

    #[test]
    fn checksum_detects_tamper() {
        let input = [MsisInstruction::new(
            1,
            MsisOp::Add,
            2,
            [8, 9, 0, 0],
            10,
            MsisType::I64,
        )];

        let mut encoded = encode_program(&input).expect("encode").bytes;
        encoded[6] ^= 0xFF;

        let err = decode_program(&encoded).expect_err("tamper must fail");
        assert_eq!(err, crate::EncodeError::ChecksumMismatch);
    }
}
