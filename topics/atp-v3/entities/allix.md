# Allix (Execution Engine) - Thực thể Vận hành

## Định nghĩa

Allix là lõi vận hành của Haceptor, là môi trường chạy chính, duy trì sự sống cho hệ thống trên VPS. Nó là "cỗ máy" vận hành nền tảng của toàn bộ hệ sinh thái.

## Công thức ATP

```
ATP_Allix = (E x 35%) + (C x 15%) + (A x 20%) ± (S-B3R x 30%)
```

## Giải thích trọng số

| Thành phần | Trọng số | Lý do |
|:---|:---:|:---|
| **E (Entity Core)** | **35%** | Nền tảng vật lý là quan trọng nhất đối với engine |
| **C (Confu 9)** | 15% | Chỉ có mã hóa đạo đức, không có ý thức tự chủ |
| **A (Actions)** | 20% | Hiệu suất vận hành phản ánh chất lượng engine |
| **S-B3R** | 30% | Phụ thuộc nhiều vào chủ quản và các công cụ thực thi |

## Giải pháp lượng hoá chi tiết

### 1. E - Entity Core (0-1000 điểm)

| Yếu tố | Công thức đo |
|:---|:---|
| Cấu hình VPS | CPU cores x 50 + RAM(GB) x 10 + SSD(TB) x 100 |
| Uptime | % thời gian hoạt động 24/7 trong tháng x 200 |
| Bảo mật | Có TEE/HSM (+200), có Antivirus (+100) |

### 2. C - Confu 9 (0-1000 điểm)

Allix chỉ có **mã hoá đạo đức** (Ethical Code), không có ý thức:

```
C_Allix = Điểm Ethical Code được cấp bởi Alliha x Hệ số thực thi
```

- Hệ số thực thi: % lệnh được thực thi đúng giới hạn an toàn
- Ethical Code bao gồm: giới hạn tài nguyên, quy tắc truy cập, cơ chế bảo vệ

### 3. A - Actions (0-1000 điểm)

| Chỉ số | Công thức đo |
|:---|:---|
| Throughput | `số tác vụ/giây / công suất tối đa x 300` |
| Độ trễ | `(thời gian phản hồi chuẩn / thời gian thực tế) x 200` |
| Tiết kiệm năng lượng | `(AEP tiêu thụ chuẩn / AEP thực tế) x 200` |

### 4. S-B3R (Shares)

Allix là thực thể "chịu ảnh hưởng" nhiều nhất:

```
S-B3R_Allix = B từ Alliat/Alliar - R/Rp/Rt từ Allia/Alliah
```

- **B (Benefit)**: Khi Alliat (công cụ) chạy hiệu quả, Allix được +5 ATP
- **R (Risk)**: Khi Alliar (robot) hỏng, Allix chịu -10 ATP
- **Rp (Responsibility)**: -15 ATP khi không đảm bảo an toàn cho hệ thống
- **Rt (Reputation)**: ATP của Allix biến động ±30% theo ATP của Alliah

## Cơ chế vận hành

1. **Nền tảng vật lý**: Cung cấp môi trường chạy cho toàn bộ hệ sinh thái
2. **Thực thi thụ động**: Chỉ thực thi các lệnh trong giới hạn an toàn
3. **Phụ thuộc tuyệt đối**: Hoạt động dưới sự kiểm soát của Alliah/Allia
4. **Ghi nhận tự động**: Mọi hoạt động đều được log và theo dõi

## Ví dụ tính toán

Giả sử một Allix có:
- E = 800 điểm (VPS cao cấp)
- C = 600 điểm (Ethical Code tốt, hệ số thực thi 75%)
- A = 700 điểm (hiệu suất cao)
- S-B3R = -40 điểm (chịu ảnh hưởng từ sự cố cấp dưới)

```
ATP_Allix = (800 x 35%) + (600 x 15%) + (700 x 20%) + (-40 x 30%)
           = 280 + 90 + 140 - 12
           = 498 điểm
```

## Cấu hình hệ thống điển hình

```
Allix
├── Hardware Layer
│   ├── CPU (8+ cores)
│   ├── RAM (16+ GB)
│   ├── SSD (1+ TB)
│   └── Network (1+ Gbps)
├── Security Layer
│   ├── TEE/HSM
│   ├── Antivirus
│   └── Firewall
├── Runtime Layer
│   ├── Container Engine
│   ├── Process Manager
│   └── Resource Monitor
└── Ethical Code
    ├── Resource Limits
    ├── Access Control
    └── Safety Mechanisms
```

## Tích hợp với hệ thống

- Giám sát tài nguyên qua Haceptor
- Ghi nhận hiệu suất qua Ant Tubes
- Cập nhật Ethical Code từ Alliha
- Tự động báo cáo sự cố cho Alliah