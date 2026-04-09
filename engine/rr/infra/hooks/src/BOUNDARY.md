# infra/hooks/ — Transport Boundary Contract (T34)
# CSA directive: strict boundary enforcement

## MUST NOT (hard rules enforced by code review gate):

1. emit APA — only core/evidence/trace/apa.rs may emit
2. call hrh::admit() — decision is core's responsibility
3. mutate payload authority field — read-only from transport
4. import from crate::hrh or crate::hbus — use local mirrors until workspace wired

## MUST (positive obligations):

1. verify FAH before loading any AMO (hook_loader.rs)
2. gate payload via AbiSchema before and after execution (abi_adapter.rs)
3. enforce WasmSandboxPolicy fuel+memory limits (wasm_bridge.rs)
4. return CoreHook trait impl — never execute inline

## Current state (P2 DONE):

- hook_loader.rs: FAH=stub (real in P3/T17), seal=stub
- wasm_bridge.rs: fuel limit enforced, file/network/host-write disabled
- abi_adapter.rs: size gate only (CBOR in P3/T18)
- cah.rs: always Continue, never aborts

## Pending (P3):

- T17: real FEH/BLAKE3 in hook_loader
- T18: CBOR decode + DIM schema in abi_adapter
- T19: workspace Cargo.toml — replace local CoreHook mirrors with rr_core::hbus::*
- T35: add read_payload(ptr,len) host fn to wasm linker
