# HACETO — Developer Guide

> infra/refine/haceto/ | Era 5 | CSA

---

## Cargo.toml

```toml
[package]
name = "haceto"
version = "2.0.0"
edition = "2021"

[dependencies]
tracing      = "0.1"
tokio        = { version = "1", features = ["rt", "time"] }  # thin wrapper only

[features]
xrm-binding = []   # Enable XRM kernel integration
rac-binding = []   # Enable RAX-T tick sync
```

---

## Quick Integration with XRM

```rust
// In xrm-kernel/src/scheduler/graph_scheduler.rs
use haceto::runtime::HacetoRuntime;

pub struct GraphScheduler {
    runtime: HacetoRuntime,
}

impl GraphScheduler {
    pub fn run_graph(&mut self, nodes: Vec<GraphNode>) {
        for node in nodes {
            self.runtime.graph.register(HacetoTask::from_node(node));
        }
        self.runtime.run_until_done();
    }
}
```

---

## Register Task via RB

```rust
// All tasks MUST register with authority binding (HCT-001)
let task = HacetoTask {
    id:           "axe.cv.detect".into(),
    priority:     200,
    dependencies: vec!["axe.preprocess".into()],
    aid:          "ha://vn.hcm.cosda.node-1".into(),
    energy:       1000,
    execute:      Box::new(|| {
        // actual execution
        Ok(())
    }),
};
runtime.scheduler.register(task);
runtime.scheduler.schedule("axe.cv.detect".into(), 0); // execute at next tick
```

---

## Cross-reference

- Canon v1: `c/readme.ail`
- Canon v2: `c/haceto-deterministic.canon.ail`
- RAX binding: `c/rax-runtime-binding.ail`
- XRM binding: `infra/avs/kernel/`