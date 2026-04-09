# RR RAC Core (Implementation Skeleton)

**Space**: `ha:/e/rr/infra/core/rac/`  
**Filesystem**: `engine/rr/infra/core/rac/`

This folder is the **RR Node** implementation skeleton for RAC core primitives.

## Canon links (AIL mapping)

```yaml
canon:
  - ha:/k/engine/infra/core/rac/c/rac-core-infra-canon.ail

references:
  - ha:/k/engine/infra/core/rac/r/rac-envelope-core-contract.ail
  - ha:/k/engine/infra/core/rac/r/rac-federation-merkle.ail
  - ha:/k/engine/infra/core/rac/r/rac-fee-model.ail
  - ha:/k/engine/infra/core/rac/r/rac-ledger-contract.ail
  - ha:/k/engine/infra/core/rac/r/rac-error-taxonomy.ail

related:
  - ha:/k/topics/rac/c/comet-architecture-canon.ail
  - ha:/k/engine/me/race/README.md
```

## Design constraints (RR node)

- `no_std` (tối giản tuyệt đối)
- deterministic-only (no clock, no floats, no hashmap ordering dependency)
- protocol core only (no transport bindings)

