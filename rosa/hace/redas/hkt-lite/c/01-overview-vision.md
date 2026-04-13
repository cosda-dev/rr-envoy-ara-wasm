# HKT-Lite — Tổng Quan & Tầm Nhìn
> Artifact: `01-overview-vision.md` | Layer: Overview | Status: CANONICAL_DRAFT

---

## 1.1 HKT-Lite là gì?

**HKT-Lite** (Hace Knowledge Think - Lite) là một **RDA Sovereign Builder** chạy on-device.

Nó không chỉ là app ghi chú. Nó hoạt động như một **nhà máy tinh lọc tri thức** — biến các cuộc hội thoại, bản thảo và ý tưởng thô thành các **particle tri thức có cấu trúc, có thể truy vấn và có thẩm quyền (authority)**.

**Core flow:**
```
Knowledge (thô) → Canonical Artifact → Engine Bootstrap Input
```

**Đầu vào điển hình:**
- File HTML export từ ChatGPT / AI conversations
- Bản thảo văn bản thô
- Ý tưởng và insight từ Human Intelligence (HI)

**Đầu ra:**
- Particle `.ail` files có structured metadata
- Crystallized artifacts (CAP/CEP/CFP) sẵn sàng cho ARE execution

---

## 1.2 Vai trò chiến lược

HKT-Lite là **cầu nối** giữa:
- Tư duy của con người (HI)
- Các tác nhân AI (AIA — Artificial Intelligence Actor)
- Hạ tầng thực thi (ARE — Autonomous Runtime Environment)

**Đảm bảo mọi đầu vào cho quá trình build engine (ME/APE) đều:**
- Deterministic — có thể tái tạo
- Verifiable — có thể kiểm chứng
- Traceable — có nguồn gốc rõ ràng

HKT-Lite là **lớp nền tảng** để kích hoạt **ME-Template-L0** — template engine cấp độ 0 cho toàn bộ hệ thống.

**T3C actors** sử dụng HKT-Lite output để build ME/APE:
- Trae
- Claude
- Cursor
- Cogen

---

## 1.3 Kiến trúc tổng thể

HKT-Lite được tổ chức thành **5 lớp phân tách** rõ ràng:

### Layer 1 — Cognitive Layer (Lớp Nhận thức)
```
Path: x/<actor_id>/
Particles: RIP, LIP, KIP, RDP
```
Nơi các ý tưởng thô (RIP), logic đề xuất (LIP) và insight (KIP) được tạo ra trong **Contribution Lane** (`x/`). Đây là sandbox không ràng buộc thẩm quyền.

### Layer 2 — Realization Layer (Lớp Hiện thực hóa)
```
Path: x/<actor_id>/ hoặc release/
Particles: RAP, REP, RFP
```
Nơi các particle **chưa kết tinh** được hình thành, đang được review và đánh giá.

### Layer 3 — Crystallized Layer (Lớp Kết tinh)
```
Path: canon/ hoặc block/
Particles: CAP, CEP, CFP
```
Các particle **bất biến, đã được sealed** bởi HI hoặc đạt multi-actor quorum. Sẵn sàng compile thành ARE execution units.

### Layer 4 — Surface Layer (Lớp Bề mặt)
```
Particles: SAP, SEP, SFP, SDP, HIP
```
Projection của tri thức lên **UI/API**. HIP (Hyper Information Particle) là lớp phủ meta-data và lineage.

### Layer 5 — Storage & Ledger Layer (Lớp Lưu trữ & Sổ cái)
```
On-device: MLB (Memory Ledger Book)
Cloud: PLB (Poly Ledger Block)
Immutable store: FRBE
Flexible store: SRBE
```
Nơi dữ liệu được tổ chức thành các khối hóa thạch (C-block/F-block) trên thiết bị và đám mây.

---

## 1.4 Stack Kiến trúc đầy đủ

```
┌─────────────────────────────────────────┐
│          UI (Authority Surface)          │
│     SAP / SEP / SFP / SDP / HIP         │
├─────────────────────────────────────────┤
│           HKT Core Logic                │
│    QITE · RCME · KGI · Index.db         │
├─────────────────────────────────────────┤
│     Refine Substrate                    │
│  haceto / hacetime / hasi / hacetral    │
├─────────────────────────────────────────┤
│       ARE ExecutionContext              │
│   CAP → CEP → CFP compile pipeline     │
├─────────────────────────────────────────┤
│     Infra Deterministic Core            │
│  MLB · PLB · FRBE · SRBE · state.mmdb  │
└─────────────────────────────────────────┘
```

> **Invariant:** HKT không bypass refine substrate. Mọi particle phải đi qua đúng pipeline.
