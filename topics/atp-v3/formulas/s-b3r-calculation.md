# Công thức tính toán S-B3R trong mô hình FAM

## Tổng quan

S-B3R là tổng hợp ròng của các luồng chia sẻ giữa một IE với các IE có liên quan trong mô hình Fractal Allia Model (FAM). Nó lượng hóa tác động của các mối quan hệ phân cấp đến thẩm quyền của thực thể.

## Công thức tổng quát

```
S-B3R_IE = [Σ (B - R - Rp - Rt) từ Property/Child] - [Σ (B - R - Rp - Rt) cho Parent/Owner]
```

## Định nghĩa các thành phần

### B - Benefit (Lợi ích)
- **Nhận ATP, tài nguyên (AEP)** từ cấp dưới
- **Hoa hồng** từ hoạt động thương mại của Property
- **Bảo trợ danh tiếng** từ cấp trên
- **Tiếp cận tài nguyên chia sẻ** trong liên minh

### R - Risk (Rủi ro)
- **Gánh chịu tổn thất** khi cấp dưới hoạt động kém
- **Bị ảnh hưởng tiêu cực** khi cấp trên vi phạm
- **Rủi ro an ninh** từ các kết nối trong mạng lưới
- **Mất mát tài nguyên** do sự cố hệ thống

### Rp - Responsibility (Trách nhiệm)
- **Nghĩa vụ báo cáo** cho cấp trên
- **Tuân thủ quy tắc** của tổ chức
- **Chịu trách nhiệm pháp lý** về hành vi của cấp dưới
- **Đảm bảo an toàn** cho các thực thể quản lý

### Rt - Reputation (Uy tín)
- **Uy tín cá nhân** bị ảnh hưởng bởi uy tín tổ chức
- **Thương hiệu** bị tác động bởi các thành viên
- **Đánh giá** từ cộng đồng và đối tác
- **Lịch sử hoạt động** và thành tích

## Công thức chi tiết theo từng loại IE

### 1. Alliha (Sovereign Human)

```
S-B3R_Alliha = Σ (B - R - Rp - Rt) từ Alliah/Alliag/Allio
```

- **B**: +5 ATP cho mỗi 100 ATP mà Alliah tạo ra
- **R**: -10 ATP cho mỗi vi phạm của Alliag cấp dưới
- **Rp**: -15 ATP khi Allio quản lý kém
- **Rt**: ±5 ATP theo biến động ATP của Coma trực thuộc

### 2. Allia (Generic Entity)

```
S-B3R_Allia = (B từ Allix/Alliat) - (R/Rp/Rt từ Allio/Alliah)
```

- **B**: +3 ATP khi các công cụ cấp dưới hoạt động hiệu quả
- **R**: -5 ATP khi các công cụ cấp dưới gặp sự cố
- **Rp**: -10 ATP khi không hoàn thành nghĩa vụ với Allio
- **Rt**: ±2 ATP theo biến động ATP của Alliah chủ quản

### 3. Allio (Organization)

```
S-B3R_Allio = [Σ B-R-Rp-Rt từ Property (Coma/Coda)] - [Σ cho Parent (Mada/Sodina)]
```

- **B**: 20% lợi nhuận từ Coma (tự động phân bổ qua Smart Contract)
- **R**: 15% tổn thất từ Coda
- **Rp**: -20 ATP khi không hoàn thành mục tiêu của Sodina
- **Rt**: ±10 ATP theo biến động ATP của Sodina

### 4. Allix (Execution Engine)

```
S-B3R_Allix = B từ Alliat/Alliar - R/Rp/Rt từ Allia/Alliah
```

- **B**: +5 ATP khi Alliat chạy hiệu quả
- **R**: -10 ATP khi Alliar hỏng
- **Rp**: -15 ATP khi không đảm bảo an toàn hệ thống
- **Rt**: ±30% theo biến động ATP của Alliah

## Ví dụ minh họa chi tiết

### Bối cảnh
Xét một **Sodina** (Quốc gia số) với các thành phần sau:

1. **Sodina** tự tạo ra **+500 ATP** từ hoạt động thương mại qua **Mada** (A)
2. Các **Coma** (cộng đồng) trực thuộc hoạt động tốt, đóng góp **+300 ATP** cho Sodina (B từ Property)
3. Một **Allix** (Engine) trong hệ thống bị tấn công, gây thiệt hại **-200 ATP** (R phát sinh)
4. **Sodina** này là thành viên của một **Uniada** (Liên minh) cấp trên. Uniada có uy tín cao (+50 Rt), nhưng cũng yêu cầu Sodina đóng góp **5%** ATP để duy trì liên minh (Rp)
5. **Alliah** (Bản sao ý chí của Sodina) thực hiện một giao dịch sai do lỗi tham số, tạo ra trách nhiệm pháp lý **-50 Rp** cho Sodina

### Tính toán S-B3R cho Sodina

**Luồng từ cấp dưới (Property/Child):**
- Nhận B từ Coma: +300 ATP
- Chịu R từ Allix: -200 ATP

**Luồng từ cấp trên (Owner/Parent):**
- Nhận Rt từ Uniada: +50 ATP
- Chịu Rp cho Uniada: -25 ATP (5% của 500)

**Luồng nội bộ:**
- Rp từ lỗi Alliah: -50 ATP

**Tổng hợp:**
```
S-B3R_ròng = (+300) + (-200) + (+50) + (-25) + (-50) = +75 ATP
```

### Tính toán ATP cuối cùng của Sodina

Giả sử:
- E = 800 điểm
- C = 700 điểm
- A = 500 điểm
- S-B3R = +75 điểm

```
ATP_Sodina = (800 x 20%) + (700 x 30%) + (500 x 20%) + (75 x 30%)
           = 160 + 210 + 100 + 22.5
           = 492.5 điểm
```

## Cơ chế theo dõi và cập nhật

1. **Real-time tracking**: Ant Tubes theo dõi tất cả luồng B-R-Rp-Rt
2. **Smart Contract**: Tự động tính toán và phân phối lợi ích
3. **Periodic reconciliation**: Điều chỉnh hàng ngày/hàng tuần
4. **Event-driven**: Cập nhật ngay lập tức khi có sự kiện quan trọng

## Công cụ hỗ trợ

- **ATP Calculator**: Công cụ tính toán tự động
- **S-B3R Dashboard**: Bảng điều khiển theo dõi luồng
- **Relationship Mapper**: Bản đồ hóa các mối quan hệ FAM
- **Impact Analyzer**: Phân tích tác động của các quyết định