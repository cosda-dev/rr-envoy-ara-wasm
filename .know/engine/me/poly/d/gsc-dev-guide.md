# POLY LEDGER — Developer Guide

---

## Quick Integration (single-node dev)

```rust
let mut gsc = GscEngine {
    state:  GlobalState { values: HashMap::new(), version: 0, root: vec![] },
    ledger: PolyLedger { chain: vec![] },
    peers:  vec![],
};

// After HACETO execution:
let delta = StateDelta {
    node_id: "axe.test".into(), tick: 1,
    changes: [("output".into(), b"hello".to_vec())].into(),
    authority: 0.8,
};
gsc.state.apply_delta(delta.clone());
let feba = gsc.make_feba(&delta, 1);
let block = Block { index: 0, tick: 1, state_root: gsc.state.root.clone(),
    prev_hash: vec![], feba_set: vec![feba], timestamp: 0 };
gsc.ledger.commit(block);
```

---

## Cross-reference

- HACETO: `infra/refine/haceto/`
- RAX-T: `infra/io/rax/`
- XRM Kernel: `infra/avs/kernel/`
- Surface SDM: `t:/hace/.know/cosda/avs/surface/e/dage-binding.ail`
- AFO Economy: `me/poly/x/afo-settlement.ail` (next step)