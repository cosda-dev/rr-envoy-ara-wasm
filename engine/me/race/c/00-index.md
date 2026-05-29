# RACE/c — Canon Knowledge Index
## RACE Concept Layer — Core Theory

```yaml
header:
  id: ACPS://engine.me.race.c.index.v2
  status: CANON
  authority: CSA
  updated: "2026-03-16"

files:
  race-comet-layer.ail:
    status: "NEW"
    covers:
      - "Comet = Actor Internet (mapping RAC/RAB/RAM/RAX ↔ TCP/IP)"
      - "RACE position in Comet layer"
      - "ROSA runtime pipeline (Actor → RAC → RQM → NKC → RR → PL)"
      - "4 trụ Reality OS: RTA/RQM/RR/PL"
      - "Comet security model"

  race-module-architecture.ail:
    status: "NEW"
    covers:
      - "RAC: Protocol Adapter (3 call modes, rac_frame structure)"
      - "RAB: Actor Binding (9 actor types, capability maps)"
      - "RAM: Address Resolution (actor/node/zone/federation schemes)"
      - "RAX: Exchange Fabric (local/p2p/cluster/global tiers)"
      - "Rust type traits for all 4 modules"

  race-actor-oae.ail:
    status: "NEW"
    covers:
      - "O-A-E philosophy aligned Rust ownership theory"
      - "9 Actor types: AH/AG/AT/AR/AO/AC/AN/AS/AX"
      - "Per-actor: ownership default / authority default / execute default"
      - "O-A-E lifecycle in RACE compile + execute phases"
      - "Rust memory safety alignment (single-owner, borrow, lifetime)"

legacy_at_root:
  race-e2e-governance.ail:
    status: "EXISTING"
    covers: "E2E governance pipeline 8 bước + pipeline variants"

  race-engine-binding.ail:
    status: "EXISTING"
    covers: "RACE↔ARME↔ARE binding + ExecutionContext seal protocol"

  race-federation-contract.ail:
    status: "EXISTING"
    covers: "AR_CONTRACT/AR_LICENSE/AR_FEDERATE + consent protocol"
```

## Quick Navigation

- **Muốn hiểu RACE trong big picture** → `race-comet-layer.ail`
- **Muốn spec 4 module Comet** → `race-module-architecture.ail`
- **Muốn hiểu Actor types** → `race-actor-oae.ail`
- **Muốn build pipeline** → `race-e2e-governance.ail` + `race-engine-binding.ail`
- **Muốn implement** → `../r/race-transport-plugin.ail` + `../r/race-rqm-integration.ail`
- **Muốn xem flows** → `../x/race-flow-examples.ail`
