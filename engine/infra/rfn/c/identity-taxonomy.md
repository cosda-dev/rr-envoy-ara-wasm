# Identity Taxonomy: RFN / FAN / FAC / FAH / AFN / AFC / AFH

Tài liệu này chuẩn hóa phân tầng định danh giữa:

- **Royal Core** (bất biến, governed, canonical)
- **Ecosystem/Commercial** (vận hành, thay đổi theo provider, tối ưu theo thị trường)
- **Alliance Functional** (phân loại nghiệp vụ/khả năng ở tầng hợp tác)

Mục tiêu: giữ **RFN** như “Physical Constants” của Era 5, trong khi vẫn cho phép hệ sinh thái bên ngoài bùng nổ qua cơ chế “HOLE fill” và negotiation.

---

## 1) Royal Layer (Core Only)

### 1.1 RFN (Royal Feature Name)

- **Ý nghĩa**: định danh năng lực *logic* được Reality Contract công nhận.
- **Tính chất**: immutable sau seal; không phụ thuộc provider; không ánh xạ trực tiếp sang path/binary.
- **Cú pháp**: Law M.C.A `mother.domain.anchor[.facet...]` (theo RFN canon).
- **Ví dụ**: `k.nkc.reh.verify`, `s.sdm.flat.put`.

### 1.2 RFC (Royal Feature Code)

- **Ý nghĩa**: mã rút gọn cho RFN để tối ưu bảng tra cứu, billing, capability matrix (HS-code styled nhưng dành cho Royal).
- **Quan hệ**: `RFC -> RFN` là mapping 1:1 (không alias).
- **Khuyến nghị encoding** (để không vi phạm rule “segment bắt đầu bằng chữ” khi cần serialize): `R<digits>` (vd `R127787`), không dùng segment thuần số.

### 1.3 RFH (Royal Feature Hash)

- **Ý nghĩa**: fingerprint để ràng buộc contract của RFN ở mức “functional contract”.
- **Khuyến nghị**: không tạo thêm hệ hash mới nếu hệ thống đã có **FEH**.
- **Đề xuất hợp nhất**: coi `RFH := FEH` (Functional Existence Hash) cho RFN-level contract.

---

## 2) Artifact Layer (Lãnh chúa/Thần dân: Commercial & Ops)

### 2.1 FAN (Feature Artifact Name)

- **Ý nghĩa**: tên gợi nhớ + phân loại domain cho artifact (human-friendly).
- **Cú pháp khuyến nghị**: `<domain>.<feature>.<ext>`
- **Ví dụ**: `fin.escrow.payment.wasm`, `sdm.flat.put.wasm`.
- **Lưu ý**: FAN là *artifact identity*, không thay thế RFN (functional identity).

### 2.2 FAC (Feature Artifact Code)

- **Ý nghĩa**: mã kỹ thuật ngắn gọn (HS-code styled) cho artifact; dùng cho tax/fees, capability matrix, routing nhanh.
- **Cú pháp khuyến nghị**: `F<digits>.<feature>.<ext>`
- **Ví dụ**: `F127787.payment.wasm`.

### 2.3 FAH (Feature Artifact Hash)

- **Ý nghĩa**: “con dấu” để san lấp HOLE; bảo đảm artifact thật sự phù hợp với IO contract + target/base.
- **Nguyên tắc**: FAH đổi nếu IO Specs hoặc Base/Platform/ABI profile đổi.
- **Công thức gợi ý** (để tương thích hệ FEH + target binding):
  - `FAH = SHA3_256( FEH || interface_id || abi_profile || target_triple || build_profile )`
- **Quan hệ thực thi**: Loader/Target vẫn phải verify seal/binary integrity (content hash + seal hash) sau khi FAH pass.

---

## 3) Alliance Functional Layer (Cross-Alliance)

### 3.1 AFN (Allia/Allio Functional Name)

- **Ý nghĩa**: định danh “nghiệp vụ/khả năng” ở tầng liên minh (cross-org), không gắn với một provider cụ thể.
- **Vai trò**: giúp taxonomy hóa ecosystem, tìm kiếm/marketplace, mapping sang RFN-R hoặc fan bundles.
- **Ví dụ**: `fin.escrow.payment`, `doc.translate.html_clean`.

### 3.2 AFC (Allia Functional Code)

- **Ý nghĩa**: mã phân loại nghiệp vụ (ISIC v5 styled extends), dùng cho reporting, governance, routing.
- **Cú pháp khuyến nghị**: `A<digits>.<afn>`
- **Ví dụ**: `A500123.fin.escrow.payment`.

### 3.3 AFH (Alliance Functional Hash)

- **Ý nghĩa**: fingerprint contract ở tầng Alliance (chuẩn hợp đồng + IO specs) để interop giữa nhiều vendor.
- **Khuyến nghị**: nếu AFN được bind về RFN/FEH, có thể coi `AFH := FEH` cho cùng contract; nếu AFN là “bundle contract”, AFH có thể là hash của composite contract.

### 3.4 ALC (Alliance Logistics Code)

- **Ý nghĩa**: mã “logistics/tariff” ở tầng Alliance (dạng HS-code/ISIC styled extends) dùng cho fees/tax/billing/capability matrix.
- **Vai trò**: không thay thế `AFC`; ALC có thể được xem như *sub-code* hoặc *routing code* phục vụ vận hành (vd pricing tier, treaty lane).
- **Cú pháp khuyến nghị**: `L<digits>.<afn>` hoặc `L<digits>.<a_code>` (luôn bắt đầu bằng chữ).

---

## 4) RFN-R / RFN-A và cách nối sang Artifact Identity

### 4.1 RFN-R (Relative)

- RFN-R là functional identity trong code/call-site (HOLE): ví dụ `s.sdm.flat.put`.

### 4.2 RFN-A (Absolute)

- RFN-A là khóa chọn implementation: `<provider>.<RFN-R>.<version>[.<flavor>...]`
- Ví dụ (normalized): `hace.s.sdm.flat.put.v1.p2`, `partner_alpha.s.sdm.flat.put.v2.speed`

### 4.3 Mapping đề xuất

RFN-A nên resolve về một “artifact tuple”:

```yaml
resolved_implementation:
  rfn_r: "s.sdm.flat.put"
  rfn_a: "hace.s.sdm.flat.put.v1.p2"
  fan: "sdm.flat.put.wasm"
  fac: "F127787.put.wasm"
  fah: "SHA3-256:..."
  rrp: "ros/infra/target/<triple>/.../put.wasm"
```

RFN-R vẫn là identity canon; RFN-A/FAN/FAC chỉ là lớp “chọn implementation” và “định danh artifact”.

---

## 5) Negotiation & Verification (HOLE fill)

Khi Royal Core gọi một RFN-R, pipeline lựa chọn implementation có thể chuẩn hóa như sau:

1. **Request**: caller phát `RFN-R` + requirements (IO interface_id, target profile, policy).
2. **Negotiation**: registry/market chọn candidate (RFN-A hoặc FAN/FAC) theo `speed/fees/friendship` và constraints.
3. **Verification**:
   - FEH match (functional contract)
   - FAH match (contract + ABI + target/base)
   - HRH governance (registration/hookpoints)
   - DNA binding (EID/tier/space)
4. **Loading**: Loader nạp artifact qua ABI Gate (RRP), verify seal/integrity, rồi execute.

---

## 6) Chuẩn hóa để tránh vi phạm Law M.C.A

- Nếu cần encode version dạng “1.2”, không dùng segment bắt đầu bằng số. Khuyến nghị: `v1.p2` hoặc `v1_2` (nhưng `_` có thể bị cấm tuỳ layer), ưu tiên `v1.p2`.
- Code prefix (RFC/FAC/AFC) luôn bắt đầu bằng chữ: `R`, `F`, `A`.
