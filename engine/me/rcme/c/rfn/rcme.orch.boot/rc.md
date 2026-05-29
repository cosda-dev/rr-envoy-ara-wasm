# rc.md — Legal Intent: rcme.orch.boot
# Human-readable legal justification — dùng cho dispute resolution RC-L3

---

## 1. Tên & Danh tính

**RFN:** `rcme.orch.boot` v1.0.0  
**Vai trò:** Trái tim điều phối của RCME — bootstrap toàn bộ execution pipeline  
**Ưu tiên:** P0 — hệ thống không thể thực thi nếu không có RFN này

---

## 2. Ý chí pháp lý (Fundamental Intention)

`rcme.orch.boot` là **cổng khởi động duy nhất hợp hiến** của RCME. Mọi RC execution đều phải đi qua cổng này. Không có đường tắt, không có bypass.

RFN này thực hiện ba nhiệm vụ hiến định:
1. **Xác thực thẩm quyền** — ATK hợp lệ trước khi bất kỳ RC nào được load
2. **Xây dựng bản đồ thực thi** — DAG → topological sort → execution plan
3. **Khai tuyến chứng cứ** — composite_rc_id + ALR gốc lên Poly Ledger

---

## 3. Ranh giới tuyệt đối (Boundary)

| Được phép | Bị cấm tuyệt đối |
|---|---|
| Load RC từ hash refs | Load RC từ URL/path động |
| Verify seal Ed25519 | Bypass seal verification |
| Dùng execution_epoch (monotonic) | Dùng wall clock time |
| Emit evidence lên Poly Ledger | Suppress evidence |
| Trả về composite_rc_id | Expose authority graph raw |

Vi phạm bất kỳ ranh giới nào → **RCME NULLIFICATION** — toàn bộ session bị hủy.

---

## 4. Quan hệ với các layer

```
ATK (từ atrust.aso.trigger)
    ↓ authority_token input
rcme.orch.boot  ←── RC refs (hash list)
    ↓ composite_rc_id + execution_plan
rcme.l1.constitution  (kiểm tra lineage RC-L1)
    ↓
rcme.sdm.hot_cache    (load warm state)
    ↓
RCVM Dispatcher (thực thi từng branch)
```

---

## 5. Nguyên tắc diễn giải (Interpretation Principle)

Khi xung đột giữa `rc.yaml` (machine law) và `rc.md` (legal intent):
- **`rc.yaml` ưu tiên tuyệt đối trong runtime**
- `rc.md` dùng cho **dispute resolution tại RC-L3**

> *"Trái tim không đập vì nó muốn — nó đập vì hệ thống ủy quyền cho nó đập."*  
> — CSA, 2026-03-10

---

## 6. Thông tin CSA

- **Phê duyệt bởi:** CSA (Chief System Architect)  
- **Ngày:** 2026-03-10  
- **Sealed bởi:** PENDING NKC  
- **Ref canon:** `ha:/.hace/rc/240/RCME-V2-SPEC.md` § II, § IV
