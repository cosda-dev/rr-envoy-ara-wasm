
---
## CHECKPOINT — 2026-03-23 (session 12: Engine Name & Storage Rules)

```yaml
cge_directive: "Engine Build Rules v1.0 — The Foundry Protocol"
skills_applied: ["strategy_thrift.ail (AIL-first)", "hace-workflow.ail"]

sources_surveyed:
  - "ha:/.hace/rules/engine-build/ipo-engine-model.ail"
  - "ha:/.hace/rules/engine-build/fractal-engine-cogen.ail"
  - "ha:/.hace/rules/engine-build/partner-rrp.ail"
  - "ha:/.hace/rules/engine-build/process.ail"
  - "ha:/.hace/rules/allia-aia-cogen-zone-rules.v1.0.ail"
  - "ha:/.hace/rules/manifest.ail"
  - "ha:/.hace/rules/includes/engine-build.ail"

rule_file_created:
  path: "ha:/.hace/rules/engine-build/engine-name-storage-rules.ail"
  size: "14931 bytes"
  sections:
    NR-001: "Naming Convention — slug <partner>-<domain>-<engine>"
    NR-002: "Storage Mapping — sovereign vs partner lanes"
    NR-003: "Domain Execution Flows (infra/me/ape/atom/vibe/nep/cep)"
    NR-004: "NEP → CEP Crystallization Pipeline"
    NR-005: "Cargo.toml Naming Compliance"
    NR-006: "Zone Access Rules (from allia-aia-cogen-zone-rules)"
    NR-007: "HOLE_NR_01_ENGINE_LOADER — partner CEP loader"

naming_audit:
  total_checked: 19
  compliant:     18
  fixed:          1  # hace_io → hace-io
  remaining_non_compliant: 0

nep_vs_cep_canonical:
  nep:
    status: Unsigned
    role:   "Cogen output — raw, unsealed"
    gate:   "NKC Conformance Trial required to promote"
  cep:
    status: Sealed
    role:   "Production-ready — FAH verified, sealed"
    formats: [.wasm, .so, .ae, .amo, .ase]
    gate:   "GlobalHookRegistry.verify_fah() MUST pass"

crystallization_pipeline:
  "vibe → nep → NKC trial → seal → cep → register → load"

key_canonical_domains:
  infra: "no_std only — D02 audit mandatory"
  me:    "Hybrid Rust+WASM — hole filler"
  ape:   "Alliag + Alliat + HI Intent → nep → cep"
  vibe:  "Cogen playground — NEVER in production RR"
  nep:   "Unsigned output path"
  cep:   "Sealed execute path"
```
