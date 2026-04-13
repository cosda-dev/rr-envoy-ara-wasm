# XRM KERNEL — Developer Guide

> infra/avs/kernel/ | Era 5 | CSA

---

## Cargo.toml

```toml
[package]
name = "xrm-kernel"
version = "1.0.0"
edition = "2021"

[dependencies]
tokio     = { version = "1", features = ["full"] }
wasmtime  = "18"
tracing   = "0.1"
bincode   = "1"
libc      = "0.2"

[features]
tee = []          # AS:/ space — TEE authority
haceto = []       # HACETO deterministic scheduler
```

---

## Initialization (Dart side)

```dart
// lib/core/xrm/xrm_bridge.dart
import 'package:flutter_rust_bridge/flutter_rust_bridge.dart';

// Initialize XRM kernel on app boot
Future<void> initXrmKernel() async {
  await RustLib.init();
  // XRM_KERNEL static initialized in Rust on first call
}

// Execute a graph node via FFI
Future<ExecResult> executeNode(GraphNode node) async {
  final bytes   = bincode.serialize(node);
  final result  = await xrm_execute_node(bytes);
  return ExecResult.fromBytes(result);
}
```

---

## Test: Authority Denied

```rust
#[tokio::test]
async fn test_authority_denied() {
    let kernel = XrmKernel::test_instance();
    let node = GraphNode {
        id:               "test.node".into(),
        authority_weight: 0.3,  // below required
        required_weight:  0.6,
        ..Default::default()
    };
    let result = kernel.execute(node).await;
    assert!(matches!(result, Err(XrmError::AuthorityDenied { .. })));
}
```

---

## Test: Local Execution

```rust
#[tokio::test]
async fn test_local_execution() {
    let kernel = XrmKernel::test_instance();
    let node = GraphNode {
        id:               "axe.test".into(),
        authority_weight: 0.8,
        required_weight:  0.5,
        hints:            vec!["latency_sensitive".into()],
        ..Default::default()
    };
    let result = kernel.safe_execute(node).await;
    assert!(result.is_ok());
}
```

---

## Cross-reference

- Canon: `c/xrm-kernel.canon.ail`
- Engineering: `e/xrm-kernel-engineering.ail`
- HACETO: `infra/refine/haceto/`
- RAX-T: `infra/io/rax/`
- Surface dart: `t:/hace/partners/claude/avs/uni-surface/lib/core/xrm/`