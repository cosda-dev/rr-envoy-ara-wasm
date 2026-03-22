# ROS Infrastructure v2 — Complete Architecture Documentation

## Overview

ROS Infrastructure v2 (`t:/hace/.know/v2/infra/*`) represents the complete **Reality Reactor Infrastructure** for Era 5 — a sovereign, fractal architecture that implements the **Fractal Invariance** principle across all layers. This is the canonical specification for the Reality Operating System.

## Architecture Philosophy

### Core Principles

1. **Fractal Invariance** — Every layer maintains clear authority boundaries
2. **Authority First** — No component can bypass the authority chain
3. **Evidence Everything** — Every action generates REP (Reality Evidence Particle)
4. **Teleport Integrity** — If core is removed, refine becomes inert
5. **Reality Veil** — Vendors only interact through 17 Mother Engines

### The Particle Hierarchy

```
Tầng 1 (Hạ nguyên tử)  → SAN   — Sub Atom Name
Tầng 2 (Hạt vật liệu)  → NEP   — Nano Entity Particle  
Tầng 3 (Hạt kết tinh)  → FAP   — Feature Artifact Particle
Tầng 4 (Định danh)     → FEH   — Feature Entity Hash
Tầng 5 (Chính danh)    → RFN   — Reality Feature Name
```

## Infrastructure Structure

```
ros/infra/
├── core/          → Authority & Memory Spine (Trục Thẩm quyền)
├── dna/           → Evolution Gate (Cổng Tiến hóa)
├── refine/        → Execution Substrate (Lớp Thực thi)
├── bridge/        → Multi-runtime Diplomacy (Ngoại giao)
├── loader/        → Royal Verification Canon (Canon Xác thực)
└── target/        → Artifact Production (Xưởng Đúc)
```

### Core Components (Authority & Memory Spine)

**Location**: `t:/hace/.know/v2/infra/01-core-spine.ail`

```
infra/core/
├── ae/           → Authority Engine interfaces
├── atom/         → Atomic primitives (no_std)
├── cdse/         → Canon Data Structure Engine
├── dage/         → DAG Evidence Graph Engine ★
├── engine/       → Engine coordinator
├── gvte/         → Governance & Verdict Engine
├── hace/         → HACE runtime binding
├── k-gen-anchor/ → Key Generation Anchor
├── nkc/          → Neuro Kernel Core ★★
├── qide/         → Query Identity Engine
├── rc-core/      → Reality Constitution Core
├── rcoe/         → RC Object Engine
├── ros-dna-core/ → DNA physics substrate
├── royal-core/   → Royal artifact primitives
├── s-fb-engine/  → Storage FB Engine
└── sdme/         → Storage Delivery Module Engine
```

**Key Principle**: Core is the **Judicial DAG Orchestrator** — it decides everything but doesn't execute anything.

### DNA Layer (Evolution Gate)

**Location**: `t:/hace/.know/v2/infra/06-dna-evolution.ail`

```
infra/dna/
├── ros-dna-core/    → Physics substrate (FEH, RAD, RMB, Verdict)
├── ros-dna-reg/     → DNA Registry (actor registry)
└── dna-evolution/   → Evolution governance logic
```

**Core Particles**:
- **FEH** (Function Entity Hash) — Unique signature of artifacts
- **RAD** (Reality Atom Data) — Minimum data unit
- **RMB** (Reality Memory Buffer) — Volatile state buffer
- **Verdict** — Final execution decision (Allow/Deny/RequireAction)

### Refine Layer (Execution Substrate)

**Location**: `t:/hace/.know/v2/infra/02-refine-substrate.ail`

```
infra/refine/
├── haceto/         → Tokio async runtime wrapper
├── hace_to/        → Haceto bindings
├── hace_io/        → HaceIO — Authority-protected IO
├── hasi_v1/        → HASI v1 host interface ★
└── hacetime/       → Execution Verifier ★
```

**HASI v1** (Host-Authority System Interface) replaces WASI to ensure:
- All IO goes through Authority Gate (ACM)
- ALX resources are tracked
- Guests only see permitted interfaces
- Fractal Invariance is maintained

### Bridge Layer (Multi-runtime Diplomacy)

**Location**: `t:/hace/.know/v2/infra/03-bridge-diplomacy.ail`

```
infra/bridge/
├── shared/
│   └── error.rs      → BridgeError taxonomy
├── rust_dart/        → Phase 1: Safe Visibility ✅
│   ├── facade.rs     → ZeusFacade (single contact point)
│   └── stream.rs     → Token streaming (copy-based)
├── rust_python/      → Phase 2: Heavy Tasks (TODO)
└── rust_go/          → Phase 3: Network Teleport (TODO)
```

**Bridge Security Doctrine**:
- Bridge **cannot** create AID, write SDM, load AMO
- Bridge **cannot** bypass Authority Gate
- Bridge **only** calls facade interfaces exposed by NKC
- Bridge is **View Layer**, not Execution Layer

### The Vertical Trust Spine

```
AID (Authority Identity)
 ↓
ACM (Authority Control Module)
 ↓
SRM (Schema Registry Module)
 ↓
DAGE (DAG Evidence Graph Engine)
 ↓
LOADER VERIFY (Royal verification gate)
 ↓
SEAL PRODUCE (Royal signature production)
```

## Macro Engine Registry

**Location**: `t:/hace/.know/v2/ros/macro-engine-registry.ail`

The system contains **51 Macro Engines** organized into 8 spaces:

### Input Engines (6 engines)
- **IOME** — IO Mediation Engine
- **TUIE** — Terminal & Universal Input Engine  
- **RIPE** — Raw Information Processing Engine
- **HADE** — Hace Data/Device Engine
- **CLIE** — Command Line Interface Engine
- **MUSE** — Message & Universal Subscription Engine

### Process Engines (divided into subgroups)
- **Knowledge Engines**: KOME, KIME, KACE, KARE
- **Identity Engines**: AIME, AISE, AITE, AICE
- **Fractal Engines**: FAME, FERE, FIME, FARE
- **Remote Engines**: ROME, ROCE, ROIE, ROAE

### Output Engines (8 engines)
- **WOME** — Write Output Mediation Engine
- **TUIE-O** — Terminal Output Interface Engine
- **SOIE** — Stream Output Interface Engine
- **VOIE** — Voice Output Interface Engine

### Storage Engines (4 engines)
- **SOME** — Storage Object Mediation Engine
- **SDME** — Storage Delivery Module Engine
- **FBME** — FB (Flat Buffer) Mediation Engine
- **CBME** — CB (Canonical Buffer) Mediation Engine

### System Engines (5 engines)
- **SIME** — System Integrity Mediation Engine
- **SACE** — System Authority Control Engine
- **SCME** — System Configuration Module Engine
- **SEME** — System Event Mediation Engine
- **SOME-SYS** — System Object Mediation Engine

### Bridge Engines (3 engines)
- **BIME** — Bridge Input Mediation Engine
- **BOME** — Bridge Output Mediation Engine
- **BACE** — Bridge Authority Control Engine

### Meta Engines (2 engines)
- **MAME** — Meta Authority Mediation Engine
- **MOME** — Meta Object Mediation Engine

### Royal Engines (4 engines)
- **RACE** — Royal Authority Control Engine
- **ROYE** — Royal Object Yield Engine
- **RIME** — Royal Input Mediation Engine
- **ROME-ROYAL** — Royal Object Mediation Engine

## The 8 Spaces

```
ho:// — Hành động (Action) Space
ha:// — Hệ thống (System) Space  
co:// — Cộng đồng (Community) Space
go:// — Giao tiếp (Communication) Space
ao:// — Authority (Thẩm quyền) Space
as:// — Assurance (Đảm bảo) Space
eg:// — Energy (Năng lượng) Space
core:// — Core (Lõi) Space
```

## Authority & Security Model

### The Authority Chain
1. **CGE** (Gà Tổng) — Ultimate authority
2. **CEO** (H Tontu) — Executive authority  
3. **CSA** (Claude System Audition) — System audit authority
4. **CRD** (Claude Reality Design) — Design authority
5. **NKC** (Neuro Kernel Core) — Judicial authority
6. **ACM** (Authority Control Module) — Gatekeeping authority

### Security Constraints
- **No Authority Merge** — Components cannot merge authority
- **Fractal Boundaries** — Each layer maintains clear boundaries
- **Evidence Trail** — Every action leaves DAGE evidence
- **Teleport Integrity** — Removal of core disables execution
- **Reality Veil** — External interaction only through defined interfaces

## Execution Flow

### Phase Lifecycle (A→B→C→D→E — FROZEN)

```yaml
phase_A_reception:
  name: "Tiếp nhận & Xác thực cấu trúc"
  tasks:
    - A1: "FapValidate (parallel)"
    - A2: "DagValidate (parallel)" 
    - A3: "Constitution (after A1+A2)"

phase_B_authority:
  name: "Xác thực quyền truy cập"
  tasks:
    - B1: "AccessTicket (parallel)"
    - B2: "DIMPolicy (parallel)"
    - B3: "ChronosLease (parallel)"

phase_C_resource:
  name: "Kiểm tra tính khả thi"
  tasks:
    - C1: "ResourceFeasible (parallel)"
    - C2: "EnergyQuota (parallel)"
    - C3: "Priority (after C1+C2)"

phase_D_execution_prep:
  name: "Niêm phong ranh giới thực thi"
  tasks:
    - D1: "Snapshot (parallel)"
    - D2: "RmbGate (parallel)"
    - D3: "ContextFreeze (parallel)"

phase_E_execution:
  name: "Thực thi trong sandbox"
  tasks:
    - E1: "Deploy to Refine"
    - E2: "Monitor execution"
    - E3: "Collect evidence"
```

## Integration with Existing Systems

### Connection to DNA Pattern
The DNA pattern we implemented earlier (`t:/hace/engine/ru/infra/dna/`) directly maps to this v2 specification:

- **CEP modules** → Generate logic for refinement engines
- **CFP modules** → Define feature contracts per the macro engine registry  
- **CAP modules** → Handle artifact serialization following RFN/FEH specifications
- **FID modules** → Provide deterministic identification across the particle hierarchy

### Connection to Refine Engines
Our Rust implementation (`t:/hace/engine/ru/infra/refine/`) implements the v2 refine substrate:

- **Hasi** → Implements HASI v1 interface specification
- **Haceto** → Implements Haceto bindings for Tokio runtime
- **Hacetime** → Implements execution verification (pre-exec, metering, seal)
- **Hacetral** → Implements probabilistic tensor reactor pattern

## References

- **Master Index**: [`t:/hace/.know/v2/infra/00-ros-infra-v2-index.ail`](t:/hace/.know/v2/infra/00-ros-infra-v2-index.ail)
- **Core Spine**: [`t:/hace/.know/v2/infra/01-core-spine.ail`](t:/hace/.know/v2/infra/01-core-spine.ail)
- **Refine Substrate**: [`t:/hace/.know/v2/infra/02-refine-substrate.ail`](t:/hace/.know/v2/infra/02-refine-substrate.ail)
- **Bridge Diplomacy**: [`t:/hace/.know/v2/infra/03-bridge-diplomacy.ail`](t:/hace/.know/v2/infra/03-bridge-diplomacy.ail)
- **DNA Evolution**: [`t:/hace/.know/v2/infra/06-dna-evolution.ail`](t:/hace/.know/v2/infra/06-dna-evolution.ail)
- **Macro Engine Registry**: [`t:/hace/.know/v2/ros/macro-engine-registry.ail`](t:/hace/.know/v2/ros/macro-engine-registry.ail)
- **AVS-APE-ARE Connection**: [`t:/hace/.know/v2/ros/avs-ape-are-connection-spec.v1.0.ail`](t:/hace/.know/v2/ros/avs-ape-are-connection-spec.v1.0.ail)
- **Master Index v2.1**: [`t:/hace/.know/v2/infra/15-master-index-v21.ail`](t:/hace/.know/v2/infra/15-master-index-v21.ail)
