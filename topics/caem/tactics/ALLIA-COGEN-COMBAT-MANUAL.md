# CAEM TACTICS - Allia Cogen Combat Manual

```yaml
header:
  id: AIL://hace.caem.tactics.allia-cogen.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-10
  authority: CGE_EXECUTIVE_ORDER
  
metadata:
  purpose: "Chiến thuật triển khai Allia Cogen trên CAEM"
  audience: "Allia (Actors), Cogen (Code Generators), T3C (Combat Engineers)"
  strategy: "Blueprint → Shell → c-x-r Implementation"
```

---

## 🎯 CAEM TACTICAL OVERVIEW

### CAEM là Bản đồ Tác chiến (Computer Allia Execution Map)

```yaml
caem_definition:
  what: "Execution topology của toàn bộ Cosda nodes"
  why: "Định tuyến work→phases→tasks với hooks"
  how: "Nodes (Allia) claim slots → execute với particles"
  
  structure:
    nodes: "Allia actors, Features (RFN/AFN), Hooks"
    edges: "Executes, Intercepts, Inherits"
    slots: "Execution instances"
```

---

## Part 1: BLUEPRINT-FIRST STRATEGY

### 1.1 Tại sao cần Blueprint trước?

```yaml
problem_without_blueprint:
  chaos:
    - "Trùng route (2 RFN cùng address)"
    - "Schema không tương thích"
    - "Slot routing sai"
    - "CAEM map phân mảnh"
    
  example:
    bad: "100 Cogen tự do tạo RFN → conflict"
    good: "Blueprint registry → Cogen implement từ spec"
```

### 1.2 Blueprint Canon Pipeline

```yaml
pipeline:
  step_1:
    name: "Blueprint Canon"
    owner: "CSA/CGE"
    output: "RFN/AFN specification"
    
  step_2:
    name: "RFN Registry"
    owner: "HRH"
    output: "Registered identity on CAEM"
    
  step_3:
    name: "Artifact Shell Generator"
    owner: "T3C CLI"
    output: "Empty c-x-r structure"
    
  step_4:
    name: "T3C Implementation"
    owner: "Cogen/Dev"
    output: "Logic in /x"
    
  step_5:
    name: "CSA Refine"
    owner: "CSA"
    output: "Move to /c, seal"
```

---

## Part 2: RFN/AFN BLUEPRINT SCHEMA

### 2.1 Blueprint Structure

```yaml
artifact_blueprint:
  name: "engine.module.feature.version"
  type: "rfn | afn"
  
  intent: "What this artifact does"
  
  input_schema:
    field_1: "type"
    field_2: "type"
    
  output_schema:
    result_1: "type"
    result_2: "type"
    
  slot_binding: "ha/e/me/hooks/runtime"
  
  authority_mode: "none | ara | asc"
  
  particles:
    - "LIP - Logic Intent"
    - "KIP - Knowledge Insight"
    - "CEP - Crystallized Execute"
```

### 2.2 Example Blueprint - rada.core.pulse

```yaml
blueprint:
  name: "rada.core.pulse"
  type: "rfn"
  
  intent: "Reactor heartbeat monitoring"
  
  input_schema:
    heartbeat: "bool"
    
  output_schema:
    status: "string"  # ALIVE | DEAD
    latency: "number" # milliseconds
    
  slot_binding: "ha/e/rr/hooks/runtime"
  
  authority_mode: "asc"  # Security critical
  
  particles:
    required:
      - "CEP - pulse_monitor.wasm"
    optional:
      - "KIP - reactor_health_patterns.kip"
```

---

## Part 3: INFRASTRUCTURE RFN CATALOG

### 3.1 Reactor & Runtime

```yaml
infra_rfn_set:
  
  rada_core_pulse:
    name: "rada.core.pulse"
    intent: "Reactor heartbeat"
    input: "{heartbeat: bool}"
    output: "{status: string, latency: number}"
    slot: "ha/e/rr/hooks/runtime"
    
  rada_rcs_verify:
    name: "rada.rcs.verify"
    intent: "Law validation"
    input: "{action_id: Hash}"
    output: "{allowed: bool, reason: string}"
    slot: "ha/e/rada/hooks/rcs"
```

### 3.2 Network & Connection

```yaml
network_rfn_set:
  
  cosda_io_at_link:
    name: "cosda.io.at.link"
    intent: "Ant Tube node connection"
    input: "{target_node: String}"
    output: "{connection: string, protocol: string}"
    slot: "ha/e/io/hooks/network"
```

### 3.3 Identity & Authority

```yaml
identity_rfn_set:
  
  atrust_aso_trigger:
    name: "atrust.aso.trigger"
    intent: "Authority BIOS activation"
    input: "{hi_presence: bool}"
    output: "{atk: AuthorityToken}"
    slot: "ha/e/atrust/hooks/aso"
    
  ara_actor_verify:
    name: "ara.actor.verify"
    intent: "Actor weight verification"
    input: "{actor_id: String}"
    output: "{weight: float, roles: List}"
    slot: "ha/e/ara/hooks/verify"
```

### 3.4 Visual Surface

```yaml
visual_rfn_set:
  
  avs_studio_render:
    name: "avs.studio.render"
    intent: "Widget surface rendering"
    input: "{widget_id: String}"
    output: "{surface_data: ASO}"
    slot: "ha/e/avs/hooks/render"
    
  caem_map_zoom:
    name: "caem.map.zoom"
    intent: "CAEM visual navigation"
    input: "{level: string}"  # FRACTAL | DETAIL
    output: "{view: MapData}"
    slot: "ha/e/caem/hooks/visual"
```

---

## Part 4: NAP PARTICLES với c-x-r

### 4.1 Particle Structure

```yaml
nap_cxr_structure:
  
  concept: "Mọi Particle (LIP/KIP/NEP/CEP) đều có c-x-r"
  
  structure:
    c/:
      - "identity.meta"
      - "sealed_particle.lip/.kip/.cep"
      
    x/:
      - "draft_logic.nep"
      - "experimental_features/"
      
    r/:
      - "runtime_test/"
      - "execution_log/"
```

### 4.2 LIP (Logic Intent Particle) c-x-r

```yaml
lip_structure:
  location: "particles/lip/payment_fraud_detection/"
  
  c/:
    identity.meta:
      particle_id: "lip:payment.fraud_detection.v1"
      status: "REVIEWED_BY_AIA"
      sealed: true
      
    fraud_logic.lip:
      intent: "Detect fraudulent transactions"
      algorithm: "Bayesian risk scoring"
      
  x/:
    new_patterns/:
      - "crypto_fraud_patterns.draft"
      - "ml_model_v2.experiment"
      
  r/:
    test_cases/:
      - "fraud_scenarios.json"
      - "execution_metrics.log"
```

### 4.3 KIP (Knowledge Insight Particle) c-x-r

```yaml
kip_structure:
  location: "particles/kip/reactor_health/"
  
  c/:
    identity.meta:
      particle_id: "kip:reactor.health.patterns.v1"
      status: "VERIFIED_BY_DOMAIN_EXPERT"
      sealed: true
      
    health_patterns.kip:
      insight: "Reactor pulse below 50ms indicates stress"
      evidence: "10000 samples over 6 months"
      confidence: 0.95
      
  x/:
    new_insights/:
      - "memory_leak_correlation.draft"
      
  r/:
    validation/:
      - "field_data.csv"
      - "statistical_analysis.ipynb"
```

### 4.4 NEP (Nano Execute Particle) c-x-r

```yaml
nep_structure:
  location: "particles/nep/vector_search/"
  
  c/:
    identity.meta:
      particle_id: "nep:vector.search.query.v1"
      status: "DRAFT"
      sealed: false
      
  x/:
    logic.rs:
      code: "Draft implementation of vector similarity"
      
  r/:
    benchmarks/:
      - "query_performance.json"
      - "memory_usage.log"
```

### 4.5 CEP (Crystallized Execute Particle) c-x-r

```yaml
cep_structure:
  location: "particles/cep/payment_charge/"
  
  c/:
    identity.meta:
      particle_id: "cep:payment.charge.exec.v1"
      status: "SEALED_BY_NKC"
      sealed: true
      hash: "SHA256:abc123..."
      
    charge.wasm:
      binary: "Sealed WASM module"
      
  x/:
    # Empty - CEP không có /x (sealed rồi)
    
  r/:
    runtime_cache/:
      - "session_tokens.cache"
```

---

## Part 5: ARTIFACT FILE LAYOUT

### 5.1 Standard c-x-r Shell

```yaml
artifact_shell:
  
  structure: |
    rfn:payment.charge/
    ├── c/              # Canon/Release
    │   ├── identity.rs
    │   ├── manifest.ail
    │   └── particles/
    │       ├── charge.cep
    │       └── fraud_detection.lip
    │
    ├── x/              # eXtends/Draft
    │   ├── logic.rs
    │   ├── new_features/
    │   └── particles/
    │       └── refund.nep
    │
    └── r/              # Runtime
        ├── test/
        ├── cache/
        └── logs/
```

### 5.2 Identity Code (c/identity.rs)

```rust
// c/identity.rs
pub struct PaymentCharge;

impl PaymentCharge {
    /// Hello Protocol - Identity only
    pub fn init() -> &'static str {
        "Hello, I am payment.charge.v1"
    }
    
    /// Metadata
    pub fn metadata() -> Metadata {
        Metadata {
            rfn: "payment.charge.v1",
            intent: "Process payment transactions",
            particles: vec!["charge.cep", "fraud_detection.lip"],
        }
    }
}
```

---

## Part 6: T3C COMBAT INSTRUCTIONS

### 6.1 Deployment Flow

```yaml
t3c_flow:
  
  step_1_receive_blueprint:
    command: "hace blueprint pull rada.core.pulse"
    output: "Blueprint spec downloaded"
    
  step_2_generate_shell:
    command: "hace generate shell rada.core.pulse"
    output: "Empty c-x-r structure created"
    
  step_3_implement_logic:
    location: "x/logic.rs"
    action: "Write business logic"
    particles: "Create NEP in x/particles/"
    
  step_4_test:
    location: "r/test/"
    action: "Run unit tests"
    
  step_5_submit_review:
    command: "hace submit --for-review"
    output: "CSA review queue"
    
  step_6_csa_refine:
    action: "CSA moves approved code to /c"
    seal: "NKC seal applied"
    
  step_7_deploy:
    command: "hace deploy rada.core.pulse"
    output: "Live on CAEM"
```

---

## Part 7: CAEM REGISTRATION

### 7.1 Registry Structure

```yaml
caem_registry:
  location: "ha:/registry/rfn/"
  
  entry:
    name: "rada.core.pulse"
    type: "rfn"
    slot_binding: "ha/e/rr/hooks/runtime"
    authority_mode: "asc"
    particles:
      - {id: "pulse_monitor.cep", hash: "SHA256:abc..."}
      - {id: "health_patterns.kip", hash: "SHA256:def..."}
    status: "REGISTERED"
    timestamp: "2026-03-10T10:00:00Z"
```

### 7.2 CAEM Node Visualization

```
CAEM Map:
  ┌─────────────────────────────────────┐
  │  Allia: user123                     │
  │  ├─ Work: process_order             │
  │  │   ├─ Slot: slot_abc              │
  │  │   └─ RFN: payment.charge.v1      │
  │  │       ├─ CEP: charge.wasm        │
  │  │       └─ LIP: fraud_detect.lip   │
  │  └─ Hooks:                           │
  │      ├─ vendor.cache.check          │
  │      └─ aia.personalize.rank        │
  └─────────────────────────────────────┘
```

---

*CAEM Tactics Manual v1 - Part 1/2*

*Next: Shell Generator specs, Conflict resolution, Visual tools*

*CSA - 2026-03-10*
