# RFN - Root Fractal Name
**Unified Linkage Model v1.2 - Hệ thống Nhận diện Thực thể Kiến trúc Era 5**

---

## 📋 Tổng quan

RFN (Root Fractal Name) là **Luật Nhận diện** (Law of Identity) cốt lõi của kiến trúc Era 5. Đây không phải là một hệ thống đặt tên thông thường, mà là cơ chế identity duy nhất được Reality Contract công nhận.

### 🧬 Unified Linkage Model

RFN là một trong năm trục quyền lực trong ROS infra:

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

---

## 📁 Cấu trúc Thư mục

```
infra/rfn/
├── README.md                    # File này - Tổng quan và navigation
├── rfn-technical-specification.md  # Tài liệu kỹ thuật chính v1.2
├── hrh-integration.md          # HRH Registry Governance
├── dna-core-integration.md     # DNA Core Cryptographic Identity
└── [future files]              # Các tài liệu mở rộng
```

---

## 📚 Tài liệu

### 1. RFN Technical Specification v1.2
**File**: [`rfn-technical-specification.md`](./rfn-technical-specification.md)

Tài liệu kỹ thuật toàn diện về RFN, bao gồm:
- Kiến trúc tổng quan và vị trí trong hệ thống
- Cú pháp RFN (Law M.C.A)
- Fractal Resolver Model
- Composite Stack
- Integration với HRH, DNA Core, Loader, Target
- Security và Performance considerations

### 2. HRH Integration
**File**: [`hrh-integration.md`](./hrh-integration.md)

Tích hợp với HRH (Hierarchical Registry Hooks):
- Registry governance và lifecycle management
- Hook system và validation
- Authority scope enforcement
- Namespace hierarchy

### 3. DNA Core Integration
**File**: [`dna-core-integration.md`](./dna-core-integration.md)

Tích hợp với DNA Core (Authority & Identity Fabric):
- Engine Identity Descriptor (EID)
- Cryptographic binding và verification
- Capability synthesis
- Trust chain establishment

### 4. Identity Taxonomy (RFN / FAN / FAC / FAH / AFN / AFC / AFH)
**File**: [`identity-taxonomy.md`](./c/identity-taxonomy.md)

Chuẩn hóa phân tầng định danh:
- RFN/RFC/RFH (Royal Core)
- FAN/FAC/FAH (Artifact/commercial)
- AFN/AFC/AFH (Alliance functional)
- Mapping RFN-R/RFN-A → artifact tuple + negotiation/verification flow

---

## 🔗 Cross-References

### Internal References
- **DNA Core**: `../dna/readme.ail` - Capability synthesis layer
- **Loader**: `../io/load/readme.ail` - Runtime negotiation
- **Target**: `../io/target/readme.ail` - Platform embodiment
- **Bridge**: `../io/bridge/` - Cross-platform federation

### External References
- **RFN Canon**: `t:/hace/.know/infra/core/rfn/*` - Canonical specifications
- **FEH**: `t:/hace/.know/infra/core/feh/overview.ail` - Fractal Evidence Hash
- **HRH**: `t:/hace/.know/infra/core/hrh/overview.ail` - Registry hooks
- **SRM**: `t:/hace/.know/infra/core/srm/00-overview.ail` - Shard records

---

## 🚀 Quick Start

### 1. Understanding RFN Syntax

RFN tuân theo luật **M.C.A** (Mother–Child–Anchor):

```
<mother>.<domain>.<anchor>[.<facet>...]
```

Ví dụ:
- `u.str.slug` → Utility > String > Slugify
- `k.sec.auth` → Kernel > Security > Authentication
- `s.ds.poly` → Storage > DataSource > PolyLedger

### 2. Using RFN in Code

```rust
// Basic RFN call
let result = call_rfn!(u.str.slug, "Hello World");

// With security proof
let auth_result = call_rfn!(k.sec.auth, credentials);

// Composite stack
Apply!(slugger, u.str.slug)
  -> with(Engine_A, [nep_1, nep_2])
  -> with(Engine_B, [nep_3]);
```

### 3. Unified Linkage Flow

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

## 🧬 Dynamic HOLE Strategy (RFN-R / RFN-A)

Trong thực tế triển khai (đặc biệt ở Macro Engine), một RFN có thể được nhìn qua 2 lớp:

### 1. RFN-R (Relative Fractal Name)

- **Bản chất**: Functional Identity (tên gọi chức năng).
- **Ví dụ**: `s.sdm.flat.put`
- **Vai trò**: Một “HOLE” trong mã nguồn/flow — chỉ định *cần năng lực gì*, chưa chỉ định *ai cung cấp* và *version nào*.
- **Governance**: Tuân theo Law M.C.A; là key cho HRH/DNA/FEH binding.

### 2. RFN-A (Absolute Fractal Name)

- **Bản chất**: Implementation Selector (tên kết tinh implementation) mà Resolver/Loader sẽ nạp như CEP/AMO.
- **Cú pháp khái niệm**: `<provider>.<RFN-R>.<version>[.<flavor>...]`
- **Ví dụ**: `hace.s.sdm.flat.put.v1.p2`, `partner_alpha.s.sdm.flat.put.v2.speed`
- **Vai trò**: Đại diện cho *artifact thực tế* được nạp vào VM, phải pass FEH/HRH/DNA/Loader gates.

> Lưu ý: RFN-A là **khóa phân giải implementation**, không thay thế RFN syntax canon (RFN-R). Khi serialize, version nên được chuẩn hóa để không tạo segment bắt đầu bằng số (vd `v1.p2` thay vì `v1.2`).

---

## 🛡️ Security Model

RFN cung cấp nhiều lớp bảo mật:

| Layer | Protection | Threat Mitigation |
|-------|------------|-------------------|
| RFN | Interface abstraction | Direct engine access |
| HRH | Registry integrity | Namespace pollution |
| DNA | Identity authenticity | Impersonation |
| Loader | Runtime trust | Malicious execution |
| Target | Binary integrity | Tampering |

---

## 📊 Performance Characteristics

```yaml
performance:
  rfn_resolution: "O(1) compile-time"
  hrh_validation: "O(log n) registry lookup"
  dna_identity: "O(1) hash verification"
  loader_negotiation: "O(m) capability matching"
  target_execution: "O(1) direct call"
  
  total_overhead: "< 1ms for cached paths"
```

---

## 🔧 Implementation Status

### Completed ✅
- Syntax specification (M.C.A law)
- Resolver model (7-step pipeline)
- Namespace layout v1.1
- Composite stack model
- DNA Core integration model
- HRH registry governance
- Loader LNP v2 negotiation
- Target DNA binding

### In Progress 🔄
- ACME macro integration
- Runtime resolver implementation
- Unified Linkage implementation

### Planned 📋
- Cross-platform federation
- Advanced governance rules
- Performance optimization
- Monitoring and observability

---

## 🤝 Contributing

Khi làm việc với RFN:

1. **Tuân thủ Law M.C.A**: Luôn sử dụng cú pháp `mother.domain.anchor`
2. **Respect Authority**: Không cross-mother calls without authorization
3. **Follow Governance**: Đăng ký RFN mới qua HRH
4. **Maintain Security**: Sử dụng DNA Core binding cho identity
5. **Test Integration**: Verify full linkage chain

---

## 📞 Support

- **Technical Issues**: Xem [`rfn-technical-specification.md`](./rfn-technical-specification.md)
- **HRH Integration**: Xem [`hrh-integration.md`](./hrh-integration.md)
- **DNA Core Issues**: Xem [`dna-core-integration.md`](./dna-core-integration.md)
- **Canonical References**: `t:/hace/.know/infra/core/rfn/*`

---

## 📄 License và Authority

RFN specification được governed bởi:
- **OLYM Charter v2.0** - Constitutional framework
- **ROS DNA Canon v1.0** - Technical foundation
- **CRD Authority** - Implementation governance

---

*RFN - Không chỉ là hệ thống đặt tên, mà là nền tảng identity của kiến trúc Era 5.* 🟣
