# AG Governance Suite — Index
> **Đường dẫn:** `infra/core/ara/g/csa/`
> **Biên soạn bởi:** CSA (Chief System Architect)
> **Phiên bản:** v1.0 | **Trạng thái:** CANONICAL_DRAFT
> **Locale:** vi-85 / EN core terms

---

## Mục đích

Bộ tài liệu này định nghĩa và chuẩn hóa **Actor AG (Authority Governance)** — lớp chủ quyền tối thượng trong HKT Federation. AG tồn tại ở tầng ngoài algebra thông thường và có quyền **rewrite** các quy tắc của hệ thống.

---

## Sơ đồ phân tầng quyền lực

```
┌─────────────────────────────────────────────────┐
│  Layer 3 — SOVEREIGN                            │
│  AG (Authority Governance)                      │
│  Vietnam · EU · US · CN · IN                    │
│  WTO · IMF · ISO · FIFA · NATO                  │
│  Islam · Hinduism · Christianity                │
│  ← AR_ENFORCE + AR_OVER_RIGHT                   │
├─────────────────────────────────────────────────┤
│  Layer 2 — GOVERNANCE                           │
│  A1 / AO / AN / GA1 / RA1 / LA1                 │
│  ← Ownership × Liability algebra               │
├─────────────────────────────────────────────────┤
│  Layer 1 — OPERATIONAL                          │
│  A2 / A3 / AC / HI / AIA / Swarm               │
│  ← UFP / ARA actions                            │
└─────────────────────────────────────────────────┘

AG ⊃ Federation (AG nằm ngoài và bao trùm federation)
```

---

## Danh sách artifacts

| File | Nội dung | Loại |
|------|----------|------|
| `01-actor-ag.md` | Định nghĩa Actor AG, AR_ENFORCE, AR_OVER_RIGHT, taxonomy | MD |
| `02-actor-ag-schema.yaml` | Schema machine-readable cho AG entity + canonical registry | YAML |
| `03-multi-ag-alliance.md` | Multi-Actor AG Alliance — 5 loại liên minh + stability conditions | MD |
| `04-macm.md` | Multi-AG Collision Model — 4 collision types, 3 resolution models | MD |
| `05-mna-collision-graph.md` | MNA Actor + Collision Graph — CG formal, edge weights, centrality | MD |
| `06-a1-wrapper-mna.md` | A1 Wrapper Architecture MNA — 4-layer (OE→LA1→RA1→GA1) | MD |
| `07-aid-schema.md` | AID Schema LA1/RA1/GA1 — namespace, attributes, invariants | MD |
| `08-aid-schema.yaml` | AID schema machine-readable + canonical examples | YAML |
| **`09-ars-crd.md`** | **ARS — 14 quyền nguyên tử × 6 lớp + CRD Collision Decomposition** | **MD** |
| **`10-ars-schema.yaml`** | **ARS schema machine-readable + AG tier profiles** | **YAML** |
| **`11-apv-gpt.md`** | **APV Model (8 trục) + Global Power Topology — algebra, dominance, gravity wells** | **MD** |
| **`12-apv-schema.yaml`** | **APV canonical registry + domain weights + collision formulas** | **YAML** |
| **`13-arm-g.md`** | **ARM_G — Authority Resolution Mechanism 5-layer + formal spec + case study** | **MD** |

---

## Quan hệ với các artifacts khác

```
infra/core/ara/g/csa/          ← Tài liệu này
      ↑
infra/core/ara/ufp/            ← UFP + UP-128 (artifacts 12-16)
      ↑
infra/core/governance/         ← MAKMP, AIA governance (artifact 06)
```

---

*Biên soạn: CSA | Phê duyệt: hi.t3g | Đây là tài liệu CANONICAL DRAFT*
