# CSA Infra Core Knowledge Synthesis Plan

```yaml
header:
  id: SMF://plan.csa.infra-core-sync.v1
  intent: KNOWLEDGE_SYNC_PLAN
  status: IN_PROGRESS
  date: 2026-03-08
  synthesizer: CSA
```

## 🎯 Core Components Inventory

### From T:/hace/.know/infra/core (70 files found)

```yaml
critical_components:
  ara:
    files: 29 files (canon + examples + insights)
    status: VERY_COMPREHENSIVE
    priority: P1 (Authority Right Action - critical)
    
  rfn:
    files: 6 files (overview, syntax, resolver, namespace)
    status: GOOD
    priority: P1 (Reality Feature Name - naming foundation)
    
  feh:
    files: 5 files (overview, composite hash, ara encoding, trust root)
    status: GOOD
    priority: P1 (Feature Entity Hash - identity)
    
  rc:
    files: 6 files (transaction, attestation, capability, binding)
    status: CANONICAL
    priority: P1 (Reality Contract - execution contract)
    
  srm:
    files: 10 files (00-09 numbered specs)
    status: VERY_COMPREHENSIVE
    priority: P2 (Shared Registry Memory - registry)
    
  hrh:
    files: 4 files (overview, manifest, ordering, integration)
    status: GOOD
    priority: P2 (Hook Registry Hierarchy - hooks)
    
  rac:
    files: 1 file (rosa spec)
    status: MINIMAL
    priority: P2 (Remote Actor Call)
    
  fap:
    files: 1 file (rosa spec)
    status: MINIMAL
    priority: P3 (Feature Alias Path)
    
  nap:
    files: 1 file (rosa spec)
    status: MINIMAL
    priority: P3 (Network Artifact Particle)
    
  runtime:
    files: 2 files (particle stack, execution notes)
    status: MINIMAL
    priority: P3
    
  particles:
    sap: 1 file (Sub-Atom Particle)
    ufp: 1 file (Unified Feature Particle)
    uip: 1 file (Unified Info Particle)
    rrp: 1 file (Reality Resource Path)
```

### From T:/hace/.hace/engine/infra/core (existing)

```yaml
existing_structure:
  amo: ✅ (overview + extract)
  ape: ✅ (overview + extract)
  feh: ✅ (overview + extract)
  rac: ✅ (overview + extract)
  rfn: ✅ (overview + extract)
  urg: ✅ (overview + ipo-contract + nodes)
  hrh: ✅ (hook-priority + policy-layering)
  
  new_directories:
    cli: ⚠️ (empty - from restructure)
    dag: ⚠️ (empty - from restructure)
    dim: ⚠️ (empty - from restructure)
    cec: ⚠️ (empty placeholder)
    
  missing_components:
    ara: ❌ (29 files in .know but not in .hace)
    rc: ❌ (6 files in .know but not in .hace)
    srm: ❌ (10 files in .know but not in .hace)
    particles: ❌ (sap, nap, fap, ufp, uip, rrp)
```

---

## 📋 Sync Strategy

### Phase 1: Create Missing Directories ✅

```yaml
directories_to_create:
  - T:/hace/.hace/engine/infra/core/ara/c/
  - T:/hace/.hace/engine/infra/core/ara/x/
  - T:/hace/.hace/engine/infra/core/rc/c/
  - T:/hace/.hace/engine/infra/core/rc/x/
  - T:/hace/.hace/engine/infra/core/srm/c/
  - T:/hace/.hace/engine/infra/core/srm/x/
  - T:/hace/.hace/engine/infra/core/nkc/c/
  - T:/hace/.hace/engine/infra/core/nkc/x/
  - T:/hace/.hace/engine/infra/core/particles/c/
  - T:/hace/.hace/engine/infra/core/particles/x/
```

### Phase 2: Sync Critical Specs (P1)

```yaml
p1_ara:
  action: Synthesize ARA canonical specs
  input: 29 files from .know/infra/core/ara/*
  output: T:/hace/.hace/engine/infra/core/ara/c/ara-synthesis.md
  priority: HIGHEST
  
p1_rc:
  action: Sync RC canonical specs
  input: 6 files from .know/infra/core/rc/c/*
  output: T:/hace/.hace/engine/infra/core/rc/c/* (copy + enhance)
  priority: HIGH
  
p1_rfn:
  action: Enhance RFN specs
  input: 6 files from .know/infra/core/rfn/*
  output: Enhanced RFN synthesis
  priority: HIGH
  
p1_feh:
  action: Enhance FEH specs
  input: 5 files from .know/infra/core/feh/*
  output: Enhanced FEH synthesis
  priority: HIGH
```

### Phase 3: Sync Important Specs (P2)

```yaml
p2_srm:
  action: Sync SRM comprehensive specs
  input: 10 files (00-09)
  output: T:/hace/.hace/engine/infra/core/srm/c/*
  
p2_hrh:
  action: Enhance HRH specs
  input: 4 files
  output: Enhanced HRH specs
  
p2_nkc:
  action: Create NKC specs
  input: .know/infra/core/nkc/*
  output: T:/hace/.hace/engine/infra/core/nkc/c/*
```

### Phase 4: Sync Particles (P3)

```yaml
p3_particles:
  action: Create unified particles spec
  input: sap, nap, fap, ufp, uip, rrp specs
  output: T:/hace/.hace/engine/infra/core/particles/c/particles-overview.ail
```

---

## 🚀 Implementation Order

```yaml
immediate:
  1: Create directories (Phase 1)
  2: Synthesize ARA (most critical)
  3: Sync RC specs
  
short_term:
  4: Enhance RFN + FEH
  5: Sync SRM
  6: Create NKC specs
  
later:
  7: Sync particles
  8: Cross-reference all specs
  9: Update INDEX.ail
```

---

## 📈 Expected Outcomes

```yaml
before_sync:
  core_components: 8 components (partial)
  total_specs: ~30 files
  coverage: 40%
  
after_sync:
  core_components: 15+ components (comprehensive)
  total_specs: ~100+ files
  coverage: 90%
  
improvement: +50% coverage
```

---

*CSA Infra Core Sync Plan*

*Target: Comprehensive core infrastructure documentation*

*Date: 2026-03-08*
