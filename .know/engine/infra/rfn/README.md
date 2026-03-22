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