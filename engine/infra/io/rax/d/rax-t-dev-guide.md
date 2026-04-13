# RAX-T — Developer Guide

## Enable RAX-T in Cargo.toml

```toml
[features]
rax-t = ["haceto/rac-binding"]
```

## Send (from XRM Kernel)

```rust
let env = RaxTProtocol::build_envelope(node, clock.tick);
send_with_retry(&shard.endpoint, env, 3).await?;
```

## Receive + Execute (in HACETO loop)

```rust
loop {
    let tick = clock.next();
    for env in teleport_scheduler.execute_ready(tick) {
        if AuthorityGuard.validate_envelope(&env).is_ok() {
            kernel.execute_envelope(env).await;
        }
    }
}
```