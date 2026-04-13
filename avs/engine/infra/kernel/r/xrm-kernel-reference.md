# XRM KERNEL — Quick Reference

| Component | File | Role |
|-----------|------|------|
| XrmKernel | src/lib.rs | Orchestrator entry |
| GraphScheduler | scheduler/graph_scheduler.rs | HACETO-backed async |
| ShardRouter | router/shard_router.rs | CODA mesh routing |
| TeleportEngine | teleport/teleport_engine.rs | RAX dispatch |
| AuthorityGuard | authority/guard.rs | ASTC validation |
| WasmSandbox | sandbox/wasm_sandbox.rs | wasmtime isolation |
| StateStore | state/state_store.rs | SDM binding |
| FFI Bridge | ffi/bridge.rs | Dart ↔ Rust ABI |

## Error Types

```rust
pub enum XrmError {
    AuthorityDenied { node: String, required: f32, actual: f32 },
    SpaceDenied(String),
    MaxRetriesExceeded(String),
    Transport(String),
    WasmError(String),
    WasmEntrypointNotFound(String),
    SdmCommitFailed(String),
}
```

## NKC: XKN-001..007

See `c/xrm-kernel.canon.ail`