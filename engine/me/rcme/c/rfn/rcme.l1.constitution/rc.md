# rc.md — Legal Intent: rcme.l1.constitution
# Ý chí pháp lý — dùng cho dispute resolution RC-L3

---

## 1. Tên & Danh tính

**RFN:** `rcme.l1.constitution` v1.0.0  
**Vai trò:** Gốc hiến pháp — cổng kiểm tra thẩm quyền tối thượng  
**Ưu tiên:** P0 — không RC nào được thực thi nếu chưa qua cổng này

---

## 2. Ý chí pháp lý (Fundamental Intention)

`rcme.l1.constitution` hiện thân nguyên tắc hiến định tối cao của RC Framework v2.4.0:

> **"∀ RC_i: ∃ path(RC_i → RC-L1) ∧ no_broken_seal(path)"**  
> *Authority Lineage Law — RC-FRAMEWORK v2.4.0, §III*

Mọi RC muốn thực thi trong RCME đều phải chứng minh được dòng dõi thẩm quyền liên tục về RC-L1. Đây không phải kiểm tra tùy chọn — đây là **luật hiến định bất di bất dịch**.

---

## 3. Ba cấp kiểm tra

| Cấp | Kiểm tra | Hậu quả thất bại |
|---|---|---|
| **Seal** | Mọi node trong chain phải có seal Ed25519 hợp lệ | RC đó: INVALID |
| **Chain** | Chain liên tục, không đứt đoạn | RC đó: INVALID |
| **L1 Root** | Cuối chain phải là RC-L1 hard-coded trong ATE | **ABORT TOÀN SESSION** |

Thất bại cấp 3 (L1 Root mismatch) là nghiêm trọng nhất: toàn bộ session bị hủy, không partial execute.

---

## 4. Nguyên tắc L1 Root

**L1 Root Hash KHÔNG được inject từ runtime input.** Nó được hard-code trong ATE (Authority Trusted Execution). Đây là biện pháp bảo vệ chống tấn công giả mạo L1 root.

Bất kỳ attempt nào inject dynamic L1 root → **ABORT** ngay lập tức, emit warning lên Poly Ledger.

---

## 5. Kết quả và hệ quả

| Kết quả | Ý nghĩa | Hành động tiếp theo |
|---|---|---|
| `ALL_VALID` | Tất cả RC có lineage hợp lệ | Tiếp tục → rcme.sdm.hot_cache |
| `PARTIAL_INVALID` | Một số RC không hợp lệ | Chỉ verified RCs được execute |
| `ALL_INVALID` | Không RC nào hợp lệ | ABORT TOÀN SESSION |

---

## 6. Ẩn dụ

> *"Gốc hiến pháp là hệ miễn dịch đầu tiên. Không có giấy tờ hợp lệ — không vào được cổng."*  
> — CSA, 2026-03-10

---

## 7. Thông tin CSA

- **Phê duyệt bởi:** CSA  
- **Ngày:** 2026-03-10  
- **Ref canon:** `ha:/.hace/rc/240/RC-FRAMEWORK-v2.4.0-GREENPAPER.ail` §III (authority_lineage_law)  
- **Ref spec:** `ha:/.hace/rc/240/RC-INTEGRATION-SPEC-v1.0.ail` §III.1
