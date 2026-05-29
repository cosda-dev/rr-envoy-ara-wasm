# Allia (Generic Entity) - Thực thể Cơ bản

## Định nghĩa

Allia là dạng IE cơ bản nhất, có thể là một dịch vụ, một tiến trình nền hoặc một thực thể chung chưa được phân loại cụ thể. Nó có thể được dùng cho nhiều mục đích khác nhau, không thiên về chức năng nào quá đặc thù.

## Công thức ATP

```
ATP_Allia = (E x 25%) + (C x 25%) + (A x 25%) ± (S-B3R x 25%)
```

## Giải thích trọng số

Trọng số đồng đều 25% cho thấy Allia là dạng IE "thuần khiết" - nó có thể được dùng cho nhiều mục đích khác nhau, không thiên về chức năng nào quá đặc thù.

## Giải pháp lượng hoá chi tiết

### 1. E - Entity Core (0-1000 điểm)

| Yếu tố | Cách đo lường | Khoảng điểm |
|:---|:---|:---|
| Loại hình Allia | Mặc định 200 điểm cho mọi Allia | 200 |
| Thời gian hoạt động | Số ngày hoạt động liên tục | 0-200 |
| Mức độ phức tạp | Số lượng API/function được đăng ký | 0-300 |
| Khả năng mở rộng | Có hỗ trợ parallel execution không | 0-300 |

### 2. C - Confu 9 (0-1000 điểm)

Allia không có ý thức đạo đức độc lập. Điểm C được **kế thừa** từ Alliha chủ quản và điều chỉnh bởi hệ số tuân thủ kỹ thuật:

```
C_Allia = C_Alliha x Hệ số tuân thủ kỹ thuật
```

Hệ số tuân thủ kỹ thuật = `(số lần thực thi đúng luật / tổng số lần thực thi) x 100%`

### 3. A - Actions (0-1000 điểm)

| Chỉ số | Công thức đo |
|:---|:---|
| Hiệu suất xử lý tác vụ | `(thời gian thực tế / thời gian cam kết) x 100` (nếu nhanh hơn thì +) |
| Độ chính xác | `(số tác vụ thành công / tổng số) x 100` |
| Tiết kiệm tài nguyên | `(AEP tiêu thụ dự kiến / AEP thực tế) x 50` |

### 4. S-B3R (Shares)

```
S-B3R_Allia = (B từ Allix/Alliat) - (R/Rp/Rt từ Allio/Alliah)
```

- Allia là cầu nối: nhận lợi ích từ công cụ (Allix), chịu trách nhiệm với tổ chức (Allio)
- **B (Benefit)**: +3 ATP khi các công cụ cấp dưới hoạt động hiệu quả
- **R (Risk)**: -5 ATP khi các công cụ cấp dưới gặp sự cố
- **Rp (Responsibility)**: -10 ATP khi không hoàn thành nghĩa vụ với Allio
- **Rt (Reputation)**: ±2 ATP theo biến động ATP của Alliah chủ quản

## Cơ chế vận hành

1. **Tính linh hoạt**: Allia có thể được cấu hình cho nhiều mục đích khác nhau
2. **Kế thừa đạo đức**: Điểm C được kế thừa từ Alliha/Alliah chủ quản
3. **Vai trò cầu nối**: Nằm giữa các công cụ thực thi và tổ chức quản lý
4. **Phụ thuộc chủ quản**: Hoạt động trong khuôn khổ được Alliah/Allio định nghĩa

## Ví dụ tính toán

Giả sử một Allia có:
- E = 600 điểm
- C = 700 điểm (kế thừa từ Alliha có C=800, hệ số tuân thủ 87.5%)
- A = 650 điểm
- S-B3R = -30 điểm

```
ATP_Allia = (600 x 25%) + (700 x 25%) + (650 x 25%) + (-30 x 25%)
           = 150 + 175 + 162.5 - 7.5
           = 480 điểm
```

## Trường hợp sử dụng

1. **Dịch vụ nền tảng**: Các dịch vụ cơ bản trong hệ sinh thái
2. **Tiến trình xử lý**: Các tiến trình batch hoặc xử lý dữ liệu
3. **API trung gian**: Các API kết nối giữa các hệ thống
4. **Thực thể tạm thời**: Các thực thể được tạo ra cho mục đích cụ thể

## Tích hợp với hệ thống

- Đăng ký chức năng với Knowledge Grid
- Theo dõi hiệu suất qua Haceptor
- Kế thừa điểm C từ chủ quản qua ToC
- Ghi nhận S-B3R qua Ant Tubes