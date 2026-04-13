# Allio (Organization) - Thực thể Tổ chức

## Định nghĩa

Allio là tổ chức vi mô, nhóm các Allia/Alliag hợp tác trong một phạm vi cụ thể. Là "ban tham mưu" hay "bộ phận" cơ bản trong cấu trúc FAM (Fractal Allia Model).

## Công thức ATP

```
ATP_Allio = (E x 20%) + (C x 30%) + (A x 20%) ± (S-B3R x 30%)
```

## Giải thích trọng số

| Thành phần | Trọng số | Lý do |
|:---|:---:|:---|
| **E (Entity Core)** | 20% | Cấu trúc tổ chức có giá trị nền tảng |
| **C (Confu 9)** | **30%** | Đạo đức tổ chức là yếu tố quản trị quan trọng nhất |
| **A (Actions)** | 20% | Hành động tập thể phản ánh hiệu quả vận hành |
| **S-B3R** | **30%** | Quản lý các mối quan hệ Fractal là vai trò chính |

## Giải pháp lượng hoá chi tiết

### 1. E - Entity Core (0-1000 điểm)

| Yếu tố | Công thức đo |
|:---|:---|
| Quy mô thành viên | `min(300, số thành viên x 10)` |
| Cấu trúc Header | Rule Agent + Legal Agent + Finance Agent (mỗi agent +100) |
| Mức độ tự động hoá | % quy trình được tự động hoá bởi AI |

### 2. C - Confu 9 (0-1000 điểm)

Điểm C của Allio là trung bình có trọng số của các thành viên, cộng với điểm minh bạch tổ chức:

```
C_Allio = (Σ C_thành_viên x Hệ số ảnh hưởng) x (1 + Minh_bạch/100)
```

- **Hệ số ảnh hưởng**: 
  - Alliha: 50%
  - Alliah/Alliag: 30%
  - Allia: 20%
- **Minh_bạch (0-100)**: Đo bằng số lượng hoạt động được ghi nhận trên public ledger

### 3. A - Actions (0-1000 điểm)

| Chỉ số | Công thức đo |
|:---|:---|
| Hiệu quả phối hợp | `(tổng ATP của thành viên / số thành viên) x 10` |
| Hoàn thành mục tiêu | % mục tiêu được hoàn thành đúng hạn x 200 |
| Giải quyết xung đột | `(số xung đột nội bộ được giải quyết / tổng số) x 100` |

### 4. S-B3R (Shares)

```
S-B3R_Allio = [Σ B-R-Rp-Rt từ Property (Coma/Coda)] - [Σ cho Parent (Mada/Sodina)]
```

**Cơ chế phân phối**:
- Lợi nhuận từ Coma: Allio nhận 20% (tự động phân bổ qua Smart Contract)
- Rủi ro từ Coda: Allio chịu 15% tổn thất
- Uy tín từ Parent: Nếu Sodina tăng 100 ATP, Allio tăng 10 Rt

## Cơ chế vận hành

1. **Quản trị tập thể**: Allio vận hành dựa trên sự hợp tác của các thành viên
2. **Phân cấp Fractal**: Vừa là tổ chức hoàn chỉnh, vừa là bộ phận của tổ chức lớn hơn
3. **Chia sẻ trách nhiệm**: Mọi thành viên đều đóng góp và hưởng lợi từ S-B3R
4. **Minh bạch**: Hoạt động được ghi nhận trên public ledger

## Ví dụ tính toán

Giả sử một Allio có:
- 15 thành viên (trong đó 2 Alliha, 5 Alliah, 8 Allia)
- E = 700 điểm
- C = 750 điểm
- A = 600 điểm
- S-B3R = +80 điểm

```
ATP_Allio = (700 x 20%) + (750 x 30%) + (600 x 20%) + (80 x 30%)
           = 140 + 225 + 120 + 24
           = 509 điểm
```

## Cấu trúc tổ chức điển hình

```
Allio
├── Header
│   ├── Rule Agent (quản lý quy tắc)
│   ├── Legal Agent (tuân thủ pháp luật)
│   └── Finance Agent (quản lý tài nguyên)
├── Members
│   ├── Alliha (chủ sở hữu)
│   ├── Alliah (quản lý viên)
│   ├── Alliag (chuyên gia)
│   └── Allia (công cụ)
└── Properties
    ├── Coma (cộng đồng con)
    └── Coda (nhóm thực thi)
```

## Tích hợp với hệ thống

- Quản lý thành viên qua Knowledge Grid
- Theo dõi hoạt động qua Ant Tubes
- Tự động phân phối lợi nhuận qua Smart Contract
- Ghi nhận minh bạch trên public ledger