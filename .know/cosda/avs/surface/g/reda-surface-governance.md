# REDA SURFACE — Governance (Modern App)

> REDA = Reality Forge workstation (modern app, web-first)

---

## Reda Surface = Full AVS Surface + XVC Canvas + XAEM Native

```yaml
reda_surface:
  id: "REDA://surface"
  desc: "Modern app — XVC visual programming + XAEM execution graph"
  platform: [windows, web, linux]
  entry: "ha:/reda/surface/lib/main_reda.dart"

  unique_features:
    - XVC Canvas (visual programming — drag blocks, connect, compile)
    - XAEM native (graphs run directly in Reda)
    - ASO Marketplace (Marda integration)
    - Full AEB + DIM + ASTC
    - XRM with shard routing to ho:/
```

---

## Reda Governance Principles

### 1. Visual = Code (equivalence)

XVC canvas output MUST be semantically equivalent to hand-written XAEM graph.
No hidden behavior in compiled graph.

### 2. Every Block is an Authority Particle

Each node in XVC canvas carries its own ASTC guard.
No ungated node execution — even in drag-drop mode.

### 3. Graph = Auditable

Every XVC-compiled graph execution is snapshotted to SDM.
Reda is NOT a black box.

### 4. Marda = Governed Marketplace

ASO published from Reda must carry:
- Alue seal
- AscWeight declared
- License declared
- Economy terms declared

### 5. XRM Authority Chain

XRM never executes without passing through SurfaceRuntime -> AuthorityGuard -> ASTC.
Reda does not get special bypass.

---

## Release Gates (Reda)

```yaml
before_publish_aso:
  - [ ] .aso has valid Alue seal
  - [ ] manifest declares license + price + royalty
  - [ ] thumbnail in public/thumbnails/
  - [ ] XVC canvas compiles without errors
  - [ ] XRM safeExecute tested (local + shard)
  - [ ] SDM snapshot verified

before_deploy_reda:
  - [ ] XVC Validator passes (0 errors)
  - [ ] ASTC guards on every AXE_BLOCK edge
  - [ ] No circular dependencies in XAEM graph
  - [ ] AEB triggers all declared in manifest
  - [ ] SLA targets met (XRM < 16ms local, < 200ms shard)
```