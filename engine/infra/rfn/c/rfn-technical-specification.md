# RFN Technical Specification v1.2
**Root Fractal Name - Hệ thống Nhận diện Thực thể Kiến trúc Era 5**

---

## Executive Summary

RFN (Root Fractal Name) là **Luật Nhận diện** (Law of Identity) cốt lõi của kiến trúc Era 5. Đây không phải là một hệ thống đặt tên thông thường, mà là cơ chế identity duy nhất được Reality Contract công nhận. Một thực thể không có RFN hợp lệ **không tồn tại** theo nghĩa Authority.

RFN hoạt động như một lớp ánh xạ bảo mật (secure mapping layer) được thực thi hoàn toàn ở compile-time bởi ACME macro engine, cho phép:
- **Trừu tượng hóa**: Gọi `_k_:nkc.reh.verify` thay vì nhớ đường dẫn phức tạp
- **Bảo mật hóa**: Ẩn cấu trúc thư mục thật của các engine cốt lõi
- **Module hóa**: Tạo hệ thống "plugin" cấp thấp với macro integration

### 🧬 Unified Linkage Model v1.0

RFN là một trong năm trục quyền lực trong ROS infra, hoạt động trong mô hình liên kết thống nhất:

```
Caller
  ↓ 
RFN (compile-time expansion) 
  ↓ 
HRH registry validation 
  ↓ 
DNA Core authority binding 
  ↓ 
Loader (LNP v2) 
  ↓ 
Target selection 
  ↓ 
Artifact execution
```

Mỗi layer kiểm soát một loại "sự thật" riêng, không chồng quyền lên layer khác.

### 🧭 Three-Plane Identity Model

RFN hoạt động trong mô hình 3 hệ định danh (Three Identity Planes):

| Plane  | Identifier         | Bản chất                   | Thời điểm phân giải | 
| ------ | ------------------ | -------------------------- | ------------------- | 
| 🌀 FAP | Fractal Alias Path | Namespace engine-space     | compile + runtime   | 
| 🧠 RFN | Root Feature Name  | Feature-level abstraction  | compile-time        | 
| 📦 RRP | Resource Real Path | Artifact physical location | loader-time         | 

Quan hệ logic: `RFN → FAP → RRP`

- **RFN** định nghĩa feature logic
- **FAP** map tới engine-space namespace  
- **RRP** là artifact physical location

---

## 1. Kiến trúc Tổng quan

### 1.1 Ba Trục Quyền Lực Trong ROS

Ta phân tách rõ vai trò của năm layer trong mô hình liên kết thống nhất:

| Layer    | Vai trò                         | Bản chất                   | Location |
| -------- | ------------------------------- | -------------------------- | -------- |
| RFN      | Logical alias mapping           | Compile-time indirection   | `infra/rfn/*` |
| FAP      | Namespace engine-space          | Fractal topology           | `infra/core/fap/*` |
| RRP      | Artifact physical location      | Resource path resolution   | `infra/core/rrp/*` |
| HRH      | Registry + lifecycle governance | Structural authority       | `infra/dna/hrh/*` |
| DNA Core | Authority & identity fabric     | Cryptographic root binding | `infra/dna/core/*` |
| Loader   | Runtime negotiation & execution | Trust enforcement          | `infra/io/load/*` |
| Target   | Platform embodiment             | Binary execution           | `infra/io/target/*` |

### 1.2 Vị trí trong Hệ thống

```
RFN (identity anchor)
├── FEH: SHA3_256(schema || shard_root || epoch) → hash-locked tới RFN
├── HRH: hook manifest → registered under RFN namespace
├── DNA Core: Engine Identity Descriptor (EID) → cryptographic binding
└── SRM: shard record → keyed by RFN hash
```

RFN là **upstream dependency** của cả 4 hệ thống. Thay đổi RFN sau seal sẽ invalidate toàn bộ FEH binding, HRH registration, và DNA Core identity.

### 1.3 Namespace Layout v1.1

```
Knowledge (spec only):   ha:/know/infra/core/rfn/*
Runtime canon (exec):    <space>:/e/rr/rfn/{mother}/*
Runtime partner:         <space>:/e/<partner>/{me,ape,avs}/*
FAP namespace:           <space>:/e/infra/core/{engine}/*
RRP artifact path:       ros/infra/target/{target}/{engine}/*
DNA Core binding:        infra/dna/core/*
HRH registry:            infra/dna/hrh/*
Loader negotiation:      infra/io/load/*
Target platform:         infra/io/target/*
```

**Knowledge tree** — zero runtime privilege, chỉ là specification.
**Runtime RR** — sovereign, immutable, FEH-bound, SRM-registered.
**Partner** — bounded, FEH-required, HRH-governed, không shadow `/e/rr/*`.
**FAP namespace** — engine-space topology, platform-agnostic.
**RRP artifact** — physical artifact location, platform-specific.
**DNA Core** — cryptographic identity binding, EngineID generation.
**HRH** — structural governance, lifecycle management.
**Loader** — runtime trust enforcement, capability negotiation.
**Target** — platform embodiment, binary execution.

---

## 2. Cú pháp RFN (Law M.C.A)

RFN tuân theo luật **M.C.A** (Mother–Child–Anchor):

```
<mother>.<domain>.<anchor>[.<facet>...]
```

### 2.1 Cấu trúc Segment

| Segment | Tên | Bắt buộc | Ràng buộc |
|---------|-----|----------|-----------|
| `mother` | Authority Root | ✅ | Tập hữu hạn — 17 Mother Engines sealed |
| `domain` | Macro / Child | ⚠️ tùy chọn | Chỉ có nghĩa trong phạm vi `mother` |
| `anchor` | Micro / Anchor Point | ✅ | Unique trong cùng `domain` |
| `facet` | Sub-engine extension | ⚠️ tùy chọn | Có thể lồng nhiều cấp |

### 2.2 17 Mother Engines (Sealed)

```yaml
authority_surface:
  - as  # Authority Surface — Sovereign Gate
  - i   # Identity
  - a   # Authority
  - e   # Economy

tech_infra:
  - k   # Kernel — Reality Crystallizer
  - rc  # Constitution
  - c   # Connectivity
  - b   # Bridge
  - u   # Utility
  - m   # Manifest
  - g   # Governance

physical_infra:
  - r   # Resource
  - p   # Particle
  - v   # Virtualization
  - s   # Storage / Poly Ledger
  - f   # Fixer
```

### 2.3 Ví dụ Hợp lệ

```
u.str.slug       → Utility > String > Slugify
k.sec.auth       → Kernel > Security > Authentication
s.ds.fb          → Storage > DataSource > Flatbase
s.ds.poly        → Storage > DataSource > PolyLedger
as.gov.asc       → AuthoritySurface > Governance > ASC
e.apa.mint       → Economy > APA > Mint
i.fid.validate   → Identity > FID > Validate
u.str.slug.vi    → Utility > String > Slugify > Vietnamese facet
```

### 2.4 Quy tắc Ký tự

- Chỉ `[a-z0-9]` và dấu chấm `.` làm separator
- Không có viết hoa, không có underscore, không có hyphen
- Mỗi segment: `[a-z][a-z0-9]*` — bắt đầu bằng chữ thường

---

### 2.5 Dynamic HOLE Strategy: RFN-R và RFN-A

Để hiện thực hóa “phân giải động” trong Macro Engine (Dynamic HOLE Strategy), ta tách 2 lớp định danh:

**RFN-R (Relative Fractal Name)**  
Là RFN theo Law M.C.A — **Functional Identity** dùng trong code/call-site và governance.

- Ví dụ: `s.sdm.flat.put`
- Là key cho: HRH registry, DNA Core EID binding, FEH derivation, SRM shard records.
- *Ý nghĩa*: “cần năng lực gì” (what), không chỉ định provider/implementation cụ thể.

**RFN-A (Absolute Fractal Name)**  
Là khóa phân giải implementation (crystallized artifact selector) mà Resolver/Loader dùng để nạp CEP/AMO.

- Cú pháp khái niệm: `<provider>.<RFN-R>.<version>[.<flavor>...]`
- Ví dụ (normalized): `hace.s.sdm.flat.put.v1.p2`, `partner_alpha.s.sdm.flat.put.v2.speed`
- *Ý nghĩa*: “ai cung cấp + version nào” (who + which), phải pass FEH/HRH/DNA/Loader gates trước khi execute.

**Chuẩn hóa version**  
Vì Law M.C.A yêu cầu mỗi segment bắt đầu bằng chữ thường, version nên được encode tránh segment bắt đầu bằng số:
- Khuyến nghị: `v<major>.p<minor>` (vd `v1.p2`) thay cho `v1.2`.

> RFN-A không thay thế RFN canon; RFN-R vẫn là identity duy nhất được Reality Contract công nhận. RFN-A là lớp “binding/selection” để materialize implementation ở runtime.

## 3. Fractal Resolver Model

Fractal Resolver là **cổng duy nhất** chuyển đổi RFN thành Engine Core có thể thực thi.

### 3.1 Resolver Pipeline (7 bước)

```
RFN input
  ↓
[1] SYNTAX GATE       — validate M.C.A format
  ↓ PASS
[2] REGISTRY LOOKUP   — tìm RFN trong Canon Registry
  ↓ FOUND
[3] AUTHORITY CHECK   — Mother boundary không bị xuyên
  ↓ ALLOW
[4] AMO LOCATE        — lấy content-addressed hash từ registry
  ↓ HASH
[5] AMO FETCH         — load từ Helio Base bằng hash
  ↓ LOADED
[6] SEAL VERIFY       — recompute SHA3-512, compare với AMO.seal
  ↓ MATCH
[7] CORE HANDLE       — trả về Engine Core handle cho Reality Reactor
```

### 3.2 Luật Không xuyên Mother

Resolver enforce hard boundary: Engine thuộc Mother `u` không được resolve sang Engine thuộc Mother `k`, và ngược lại.

```
ALLOWED:   u.str.slug  →resolve→  u.str.slug.wasm
ALLOWED:   k.sec.auth  →resolve→  k.sec.auth.so
FORBIDDEN: u.str.slug  →directly_invoke→  k.sec.auth
```

### 3.3 Content-Addressed Resolution

AMO được locate bằng hash của content, không phải path. Registry lưu:
```yaml
rfn: "u.str.slug"
amo_hash: "SHA3-256:0xabc..."
amo_size: 204800
sealed_at: "2026-02-06T10:30:00Z"
```

---

## 4. Composite Stack

Khi một `Apply!` sử dụng cú pháp `Multi-With`, hệ thống tạo ra một **Composite Stack** — chuỗi RFN được execute tuần tự hoặc song song.

### 4.1 Stack Invariants

1. **Sequence Order** — `with` chạy từ trên xuống, không parallel (trừ khi explicit `with_parallel`)
2. **Mother Isolation** — Mỗi `with` chỉ được load Engine thuộc cùng Mother hoặc Mother đã được HI authorize
3. **NEP Accumulation** — Hook NEP (`hok-*`) được đăng ký xuyên suốt vòng đời của alias
4. **No Overlap** — Hai NEP trong cùng stack không được có conflicting hook points

### 4.2 Authority Weight

```
stack_weight = min(w_A, w_B, w_C, ...)
```

Stack không thể có authority weight cao hơn component yếu nhất.

---

## 5. Security Architecture

### 5.1 RFN như Security Execution Engine

RFN tạo ra một lớp vỏ bảo mật (security wrapper) quanh các engine thật:

```yaml
enforced_checks:
  pre_call:
    - "Kiểm tra RFN có hợp lệ và tồn tại trong registry không"
    - "Kiểm tra authority của caller dựa trên RAD"
    - "Nếu function yêu cầu truy cập bộ nhớ, tự động bind vào RMB"
  during_call:
    - "Tất cả code được sinh ra đều là `no_std` và `no_alloc`"
    - "Kết quả trả về luôn được bọc trong `Result<Verdict, Error>`"
  post_call:
    - "Tự động ghi log dưới dạng REP và gửi xuống `_s_` để lưu trữ"
```

### 5.2 Mapping Example

```
source_rfn: "_k_:nkc.reh.verify"
target_implementation:
  macro: "acme::reh::verify!"
  description: "Khi AIA gọi _k_:nkc.reh.verify, macro ACME sẽ mở rộng thành lời gọi đến hàm verify thực tế trong module reh của NKC, được bọc trong các lớp bảo mật và kiểm tra"
```

---

## 6. RFN → FAP → RRP Resolution Chain

### 6.1 Three-Plane Resolution

Khi RFN được gọi, chuỗi phân giải 3-plane diễn ra:

```rust
// RFN call: _k_:nkc.reh.verify
let result = call_rfn!(_k_:nkc.reh.verify, proof);
// ACME macro expansion:
RFN::resolve_to_fap("_k_:nkc.reh.verify")     // RFN → FAP
FAP::resolve_to_rrp("ha:/e/hace/infra/core/nkc/reh")  // FAP → RRP
RRP::load_artifact("t:/hace/engine/hace/infra/core/nkc_reh.wasm")  // RRP → Execution
```

### 6.2 RFN → FAP Mapping

RFN map tới FAP (Fractal Alias Path):

```yaml
rfn_fap_mapping:
  rfn: "_k_:nkc.reh.verify"
  fap: "ha:/e/infra/core/nkc/reh"
  
  mapping_rules:
    - mother: "k" → "ha:/e/infra/core/kernel"
    - domain: "nkc" → "nkc"
    - anchor: "reh" → "reh"
    - facet: "verify" → implicit in engine interface
```

### 6.3 FAP → RRP Resolution

FAP được loader resolve sang RRP (Resource Real Path):

```yaml
fap_rrp_resolution:
```yaml
fap_rrp_resolution:
  fap: "ha:/e/hace/infra/core/nkc/reh"
  target_dependent_mapping:
    wasm32-are-hace: "t:/hace/engine/hace/infra/core/nkc_reh.wasm"
    x8664-gnu-hace: "t:/hace/engine/hace/infra/core/nkc_reh.so"
    are-native: "t:/hace/engine/hace/infra/core/nkc_reh.native"
```
    
  resolution_rules:
    - FAP is platform-agnostic
    - RRP is platform-specific
    - One FAP may map to multiple RRP
```

### 6.4 Complete Resolution Example

```
RFN: _k_:nkc.reh.verify
  ↓ (compile-time)
FAP: ha:/e/infra/core/nkc/reh
  ↓ (loader-time)
RRP: ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm
  ↓ (execution)
dyloader.load() → execution
```

RFN **không biết**: Platform, Target, Binary, CA chain
RFN chỉ biết: `logical function identity`

### 6.5 Direct FAP Usage

FAP có thể được gọi trực tiếp (bỏ qua RFN):

```rust
// Direct FAP call
let result = #e!("ha:/e/infra/core/nkc/reh");

// FAPE resolution
FAPResolver::resolve("ha:/e/infra/core/nkc/reh")
  → autoload rules
  → RRP artifact
  → execution
```

### 6.6 Direct RRP Usage

RRP có thể được gọi trực tiếp (raw artifact loading):

```rust
// Direct RRP call
let result = dyloader.load("ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm");

// No abstraction, no security layer
// Only for infra/internal usage
```

### 6.7 When to Use Which Plane

| Identifier | Use Case | Security Layer | Performance |
|------------|----------|----------------|-------------|
| **RFN** | Application logic, feature calls | Always enforced | Compile-time optimized |
| **FAP** | Engine internal, cross-space | Configurable | Runtime resolution |
| **RRP** | Infra, target-specific loading | None | Direct loading |

### 6.8 DNA Core Integration

DNA Core vẫn đóng vai trò trong 3-plane model:

```yaml
eid_integration:
  rfn_binding: "DNA binds EID to RFN"
  fap_validation: "DNA validates FAP namespace"
  rrp_verification: "DNA verifies RRP integrity"
  
  engine_identity:
    logical: "RFN: _k_:nkc.reh.verify"
    spatial: "FAP: ha:/e/infra/core/nkc/reh"
    physical: "RRP: ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm"
```

### 6.3 HRH Registry Integration

HRH chịu trách nhiệm:
1. Đăng ký RFN vào namespace
2. Đảm bảo uniqueness
3. Gắn metadata lifecycle
4. Quản lý deprecate
5. Cấp authority scope

```yaml
rfn_hrh_binding:
  registration: "HRH::register_rfn(rfn, metadata)"
  validation: "HRH::validate_scope(rfn, caller_authority)"
  lifecycle: "HRH::manage_deprecation(rfn, timeline)"
```

### 6.4 FEH (Fractal Evidence Hash)

FEH được compute từ schema record gắn với RFN:
```
FEH = SHA3_256(schema || shard_root || epoch)
```

FEH hash-locked tới RFN, tạo ra binding không thể thay đổi sau seal.

---

## 7. Loader–Target–DNA Alignment

### 7.1 Loader Negotiation (LNP v2)

Loader dùng EID từ DNA Core để:
* Tìm target phù hợp
* Kiểm tra ABI compatibility
* Verify seal integrity
* Kiểm tra CA chain

```yaml
loader_pipeline:
  input: "EID from DNA Core"
  steps:
    - target_selection: "Match EID.namespace == target.manifest.namespace"
    - abi_check: "Verify interface compatibility"
    - seal_verify: "Validate binary + manifest + engine_id"
    - ca_chain_verify: "Check certificate chain"
  output: "validated_target_handle"
```

### 7.2 Target DNA Binding

Trong `target.toml`:

```toml
[dna]
engine_id = "SHA3-256:0xabc..."
tier = "infra"
space = "ha"
mother = "k"
domain = "nkc"
anchor = "reh"
```

Seal phải bind: `binary + manifest + engine_id`

### 7.3 Unified Trust Flow

Full chain từ RFN đến execution:

```
RFN alias
  ↓ 
ACME compile expansion 
  ↓ 
HRH registry check 
  ↓ 
DNA identity resolution 
  ↓ 
Loader LNP v2 
  ↓ 
Capability match 
  ↓ 
CA chain verification 
  ↓ 
Target binding 
  ↓ 
IPO execution
```

### 7.4 Authority Segmentation

| Layer       | Can modify        | Cannot modify      |
| ----------- | ----------------- | ------------------ |
| RFN         | alias mapping     | CA chain           |
| HRH         | registry metadata | binary             |
| DNA         | identity binding  | runtime capability |
| Loader core | target selection  | identity hash      |
| Hook layer  | none critical     | authority          |

---

## 8. Implementation Details

### 8.1 Static Mapping Table (ACME Macro)

ACME macro sẽ thu thập tất cả các `#[rfn(...)]` attribute và tạo ra cấu trúc dữ liệu tĩnh:

```rust
pub mod rfn_registry {
    pub enum RfnTarget {
        NkcRehVerify,
        NkcRmbBind,
        // ... các target khác
    }

    pub const fn resolve(rfn: &str) -> Option<RfnTarget> {
        match rfn {
            "_k_:nkc.reh.verify" => Some(RfnTarget::NkcRehVerify),
            "_k_:nkc.rmb.bind" => Some(RfnTarget::NkcRmbBind),
            _ => None,
        }
    }
}
```

### 8.2 Compile-time Resolution

```rust
// AIA/Trae viết:
let result = call_rfn!(_k_:nkc.reh.verify, proof);

// Macro `call_rfn!` mở rộng thành:
// 1. DNA::resolve_identity(hash)
// 2. HRH::validate_scope()
// 3. Loader::negotiate_capabilities()
// 4. Target binding & execution
```

### 8.3 Fractal Invariance

Ở mọi tier (infra / e / k / r / s), mô hình lặp lại:
```
Alias → Registry → Identity → Loader → Target
```

Đây chính là fractal architecture.

---

## 9. Migration và Compatibility

### 9.1 v1.1 → v1.2 Migration (Unified Linkage)

```yaml
migration:
  scope: "RFN-HRH-DNA-Loader-Target integration"
  breaking_change: false
  requires_rehash: false
  requires_rebind: false
  
  new_integrations:
    - "DNA Core identity binding"
    - "HRH registry governance"
    - "Loader LNP v2 negotiation"
    - "Target DNA alignment"
  
  preserved_elements:
    - "RFN syntax and semantics"
    - "FEH hash formula"
    - "SRM registry structure"
    - "AMO content addressing"
```

### 9.2 Backward Compatibility

- RFN syntax: PRESERVED — M.C.A law unchanged
- FEH hash: PRESERVED — formula unchanged
- SRM registry_id: PRESERVED — record unchanged
- HRH hook_id: PRESERVED — namespace unchanged
- AMO content hash: PRESERVED — content unchanged
- DNA Core: NEW — identity binding layer
- Loader integration: NEW — runtime negotiation

---

## 10. Validation Rules

### 10.1 Syntax Validation

```yaml
validation:
  pattern_regex:
    rule: "Full RFN MUST match ^[a-z][a-z0-9]*(\\.[a-z][a-z0-9]*){1,4}$"
    failure: RFN_SYNTAX_VIOLATION
```

### 10.2 Runtime Validation

```yaml
boundary_rules:
  rule_1: "/e/rr/* is sovereign — cannot be overridden by partner"
  rule_2: "Partner engines MUST bind via FEH before execute"
  rule_3: "HRH only injects at declared hookpoints"
  rule_4: "Knowledge tree has zero execution privilege"
  rule_5: "Partner cannot shadow RR"
```

### 10.3 Unified Linkage Validation

```yaml
governance_rules:
  rfn_layer:
    cannot_access: "file path, binary, CA chain"
    must_use: "HRH registry, DNA Core identity"
  
  hrh_layer:
    cannot_override: "DNA Core identity"
    must_manage: "RFN lifecycle, metadata"
  
  dna_layer:
    cannot_select: "runtime target"
    must_bind: "cryptographic identity"
  
  loader_layer:
    cannot_override: "RFN resolution"
    must_enforce: "trust, capability negotiation"
  
  target_layer:
    cannot_modify: "identity hash"
    must_execute: "binary with DNA binding"
```

---

## 11. Use Cases và Examples

### 11.1 Basic RFN Usage

```rust
// Gọi utility function
let slug = call_rfn!(u.str.slug, "Hello World");

// Authentication
let auth_result = call_rfn!(k.sec.auth, credentials);

// Storage operation
let data = call_rfn!(s.ds.fb.get, key);
```

### 11.2 Composite Stack

```rust
Apply!(slugger, u.str.slug)
  -> with(Engine_A, [nep_1, nep_2])
  -> with(Engine_B, [nep_3])
  -> with(Engine_C, [nep_4, nep_5]);
```

### 11.3 Cross-Mother Authorization

```rust
// Cần HI RC Frame cho cross-mother call
RCFrame::authorize_cross_mother("u.str.slug", "k.sec.auth")?;
let result = call_rfn!(k.sec.auth, data);
```

### 11.4 Unified Linkage Flow

```rust
// Full RFN → DNA → Loader → Target flow
let result = call_rfn!(_k_:nkc.reh.verify, proof);
// Expands to:
// 1. DNA::resolve_identity("k.nkc.reh.verify") -> EID
// 2. HRH::validate_scope(EID, caller_auth) -> OK
// 3. Loader::negotiate_capabilities(EID) -> target_handle
// 4. Target::execute(target_handle, proof) -> verdict
```

---

## 12. Performance Considerations

### 12.1 Compile-time Optimizations

- RFN resolution hoàn toàn ở compile-time, không có runtime overhead
- Static mapping table cho phép O(1) lookup
- Macro expansion đảm bảo zero-cost abstraction
- DNA Core identity resolution được cache ở compile-time

### 12.2 Runtime Performance

- Content-addressed loading đảm bảo deterministic behavior
- Seal verification chỉ thực hiện một lần per AMO
- Authority caching cho repeated calls
- Loader capability negotiation được memoized
- Target binding validated once per EID

### 12.3 Unified Linkage Performance

```yaml
performance_characteristics:
  rfn_resolution: "O(1) compile-time"
  hrh_validation: "O(log n) registry lookup"
  dna_identity: "O(1) hash verification"
  loader_negotiation: "O(m) capability matching"
  target_execution: "O(1) direct call"
  
  total_overhead: "< 1ms for cached paths"
```

---

## 13. Security Analysis

### 13.1 Threat Mitigation

| Threat | Mitigation |
|--------|------------|
| Direct engine access | RFN gateway enforcement |
| Authority escalation | Mother boundary checks |
| Code injection | Compile-time macro expansion |
| Path traversal | Content-addressed resolution |
| Runtime tampering | Seal verification |
| Identity spoofing | DNA Core cryptographic binding |
| Registry poisoning | HRH governance validation |
| Target substitution | Loader verification & CA chain |

### 13.2 Security Properties

- **Confidentiality**: Ẩn cấu trúc thư mục thật
- **Integrity**: Seal verification và content-addressing
- **Availability**: Deterministic resolution và caching
- **Authorization**: Mother boundary và RAD checks
- **Identity**: DNA Core cryptographic binding
- **Governance**: HRH registry validation
- **Trust**: Loader CA chain verification

### 13.3 Unified Security Model

```yaml
security_layers:
  rfn:
    protects: "interface abstraction"
    prevents: "direct engine access"
  
  hrh:
    protects: "registry integrity"
    prevents: "namespace pollution"
  
  dna:
    protects: "identity authenticity"
    prevents: "impersonation"
  
  loader:
    protects: "runtime trust"
    prevents: "malicious execution"
  
  target:
    protects: "binary integrity"
    prevents: "tampering"
```

---

## 14. Strategic Outcome

Khi kết hợp RFN + HRH + DNA Core + Loader + Target, chúng ta có:

### 14.1 Unified Linkage Benefits

- **Logical abstraction**: RFN cung cấp interface ổn định
- **Structural governance**: HRH quản lý lifecycle và namespace
- **Cryptographic identity**: DNA Core đảm bảo authenticity
- **Capability-aware runtime**: Loader enforce trust và negotiation
- **Multi-target portability**: Target binding với platform flexibility
- **Cross-alliance treaty enforcement**: Toàn bộ chain được bảo vệ

### 14.2 Why This Matters

Nếu chỉ có RFN: → compile abstraction nhưng runtime vẫn có thể bị thay binary.
Nếu chỉ có Loader: → runtime safe nhưng alias không được kiểm soát.
Nếu không có DNA: → identity có thể bị giả mạo.

Khi năm layer kết hợp:
```
Name (RFN) → Registry (HRH) → Identity (DNA) → Execution (Loader) → Platform (Target)
```

Ta đạt được:
- Compile-time abstraction
- Runtime cryptographic trust
- Namespace governance
- Platform adaptability
- Fractal invariance

### 14.3 Conclusion

RFN (Root Fractal Name) trong mô hình liên kết thống nhất v1.2 là một hệ thống nhận diện thực thể cực kỳ tinh vi, kết hợp:

1. **Trừu tượng hóa**: Cung cấp interface ổn định cho các engine
2. **Quản trị hóa**: HRH đảm bảo structural governance
3. **Bảo mật hóa**: DNA Core tạo cryptographic binding
4. **Thực thi hóa**: Loader enforce runtime trust
5. **Nền tảng hóa**: Target cung cấp platform embodiment

RFN không chỉ là một hệ thống đặt tên — nó là **nền tảng identity** của toàn bộ kiến trúc Era 5, đảm bảo tính bảo mật, module hóa, và khả năng mở rộng của hệ thống thông qua mô hình liên kết thống nhất.

---

## Appendix

### A. RFN Canon References

- RFN-CANON-00-OVERVIEW: `overview.ail`
- RFN-CANON-01-SYNTAX: `syntax.ail`
- RFN-CANON-02-RESOLVER: `resolver-model.ail`
- RFN-CANON-03-COMPOSITE: `composite-stack.ail`
- RFN-CANON-04-NAMESPACE-V11: `namespace-layout-v11.ail`

### B. Cross-References

- FEH: `t:/hace/.know/infra/core/feh/overview.ail`
- HRH: `t:/hace/.know/infra/core/hrh/overview.ail`
- SRM: `t:/hace/.know/infra/core/srm/00-overview.ail`
- DNA Core: `t:/hace/.hace/engine/infra/dna/readme.ail`
- Loader: `t:/hace/.hace/engine/infra/io/load/readme.ail`
- Target: `t:/hace/.hace/engine/infra/io/target/readme.ail`

### C. Implementation Status

- ✅ Syntax specification complete
- ✅ Resolver model defined
- ✅ Namespace layout v1.1 ratified
- ✅ Composite stack model complete
- ✅ DNA Core integration model defined
- ✅ HRH registry governance specified
- ✅ Loader LNP v2 negotiation flow
- ✅ Target DNA binding requirements
- 🔄 ACME macro integration in progress
- 🔄 Runtime resolver implementation in progress
- 🔄 Unified Linkage implementation in progress

### D. Unified Linkage Canon Structure

```
infra/
 ├─ dna/
 │   ├─ core/           # DNA Core identity binding
 │   ├─ hrh/            # HRH registry governance
 │   └─ authority/      # Authority descriptor management
 ├─ io/
 │   ├─ load/           # Loader LNP v2 negotiation
 │   ├─ target/         # Target platform binding
 │   └─ bridge/         # Cross-platform federation
 └─ rfn/                # RFN technical specification
```
