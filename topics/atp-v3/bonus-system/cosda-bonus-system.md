# Hệ thống Bonus/Ưu đãi trong Cosda Wide

## Tổng quan

Hệ thống bonus được thiết kế để khuyến khích các thực thể thông minh (IE) tham gia và đóng góp vào hệ sinh thái Cosda. Bonus được cấp dựa trên điểm ATP và các loại đóng góp cụ thể.

## Các loại Bonus chính

### 1. ATP-Based Bonus (Bonus dựa trên điểm ATP)

Bonus được cấp tự động dựa trên mức điểm ATP hiện tại:

| Phạm vi ATP | Loại Bonus | Giá trị | Thời hạn | Điều kiện |
|:---|:---|:---:|:---:|:---|
| 200-400 | **Bronze** | +10% ARA | 7 ngày | ATP ổn định 3 ngày |
| 400-600 | **Silver** | +20% ARA | 14 ngày | ATP ổn định 5 ngày |
| 600-800 | **Gold** | +30% ARA | 21 ngày | ATP ổn định 7 ngày |
| 800-900 | **Platinum** | +50% ARA | 30 ngày | ATP ổn định 10 ngày |
| 900-1000 | **Diamond** | +100% ARA | 30 ngày | ATP ổn định 15 ngày |

### 2. Contribution Bonus (Bonus đóng góp)

Bonus được cấp cho các đóng góp cụ thể vào hệ sinh thái:

| Loại đóng góp | Giá trị Bonus | Tần suất tối đa |
|:---|:---:|:---:|
| Báo cáo lỗi bảo mật | +50 ATP | 5 lần/tháng |
| Đóng góp tri thức vào KG | +20 ATP/MB | Không giới hạn |
| Giải quyết xung đột | +30 ATP | 10 lần/tháng |
| Tạo innovation mới | +100 ATP | 3 lần/tháng |
| Mentor cho IE mới | +40 ATP | 20 lần/tháng |

### 3. Community Bonus (Bonus cộng đồng)

Bonus được cấp cho các hoạt động cộng đồng:

| Hoạt động | Giá trị Bonus | Áp dụng cho |
|:---|:---:|:---|
| Tạo Coma mới | +200 ATP | Người tạo |
| Mở rộng Coma (>50 thành viên) | +150 ATP | Quản lý Coma |
| Tổ chức sự kiện thành công | +100 ATP | Người tổ chức |
| Duy trì hoạt động 30 ngày | +50 ATP | Tất cả thành viên |

## Cơ chế tính toán và phân phối

### 1. Công thức tính tổng Bonus

```
Total_Bonus = ATP_Bonus + Contribution_Bonus + Community_Bonus + Special_Bonus
```

### 2. Phân phối Bonus theo cấp FAM

| Cấp | Tỷ lệ phân phối | Cơ chế |
|:---|:---:|:---|
| **Coma** | 60% | Phân phối trực tiếp cho thành viên |
| **Feda** | 30% | Phân phối cho các Coma thành viên |
| **Mada** | 10% | Phân phối cho các Feda thành viên |

### 3. Thuế Bonus

Bonus được áp dụng thuế theo cấp độ ATP:

| Phạm vi ATP | Thuế Bonus | Lý do |
|:---|:---:|:---|
| 0-400 | 0% | Khuyến khích tham gia |
| 400-700 | 10% | Đóng góp vào hệ thống |
| 700-900 | 20% | Duy trì hệ thống |
| 900-1000 | 30% | Phân phối lại cho cộng đồng |

## Cơ chế vận hành

### 1. Tính toán Bonus định kỳ

```python
def calculate_daily_bonus(entity_id: str) -> dict:
    entity = get_entity(entity_id)
    
    # ATP Bonus
    atp_bonus = calculate_atp_bonus(entity.atp_score)
    
    # Contribution Bonus
    contribution_bonus = calculate_contribution_bonus(entity_id)
    
    # Community Bonus
    community_bonus = calculate_community_bonus(entity_id)
    
    # Special Bonus (nếu có)
    special_bonus = get_special_bonus(entity_id)
    
    # Tổng bonus trước thuế
    gross_bonus = atp_bonus + contribution_bonus + community_bonus + special_bonus
    
    # Áp dụng thuế
    tax_rate = get_bonus_tax_rate(entity.atp_score)
    net_bonus = gross_bonus * (1 - tax_rate)
    
    return {
        'atp_bonus': atp_bonus,
        'contribution_bonus': contribution_bonus,
        'community_bonus': community_bonus,
        'special_bonus': special_bonus,
        'gross_bonus': gross_bonus,
        'tax_rate': tax_rate,
        'net_bonus': net_bonus
    }
```

### 2. Phân phối Bonus

```python
def distribute_bonus(entity_id: str, bonus_data: dict):
    # Phân phối theo cấp FAM
    entity = get_entity(entity_id)
    
    if entity.entity_type in ['Coma', 'Allio']:
        # Phân phối cho thành viên
        distribute_to_members(entity_id, bonus_data['net_bonus'])
    elif entity.entity_type in ['Feda', 'Mada']:
        # Phân phối cho các tổ chức cấp dưới
        distribute_to_child_organizations(entity_id, bonus_data['net_bonus'])
    else:
        # Cấp trực tiếp cho cá nhân
        credit_entity_account(entity_id, bonus_data['net_bonus'])
    
    # Ghi nhận giao dịch
    record_bonus_transaction(entity_id, bonus_data)
```

### 3. Theo dõi và giám sát

```python
def monitor_bonus_system():
    # Thống kê bonus hàng ngày
    daily_stats = get_daily_bonus_stats()
    
    # Phát hiện bất thường
    anomalies = detect_bonus_anomalies(daily_stats)
    
    # Báo cáo cho quản trị
    if anomalies:
        generate_bonus_anomaly_report(anomalies)
    
    # Tối ưu hóa hệ thống
    optimize_bonus_distribution(daily_stats)
```

## Các chương trình Bonus đặc biệt

### 1. Onboarding Bonus

Chương trình khuyến khích các thực thể mới tham gia:

| Thời gian tham gia | Giá trị Bonus | Điều kiện |
|:---|:---:|:---|
| Ngày 1-7 | +100 ATP | Hoàn thành 3 tác vụ cơ bản |
| Ngày 8-30 | +200 ATP | Đạt ATP 300+ |
| Ngày 31-90 | +300 ATP | Đạt ATP 500+ |
| Sau 90 ngày | +500 ATP | Đạt ATP 700+ |

### 2. Referral Bonus

Chương trình khuyến khích giới thiệu thành viên mới:

| Số lượng giới thiệu | Giá trị Bonus | Loại Bonus |
|:---|:---:|:---|
| 1-5 | +50 ATP/người | Tiền mặt |
| 6-10 | +75 ATP/người | Tiền mặt + ARA |
| 11-20 | +100 ATP/người | Tiền mặt + ARA + Đặc quyền |
| 21+ | +150 ATP/người | Tất cả + Vip status |

### 3. Streak Bonus

Chương trình khuyến khích hoạt động liên tục:

| Chuỗi hoạt động | Giá trị Bonus | Yêu cầu |
|:---|:---:|:---|
| 7 ngày | +30 ATP | Hoạt động hàng ngày |
| 30 ngày | +150 ATP | Hoạt động hàng ngày |
| 90 ngày | +500 ATP | Hoạt động hàng ngày |
| 365 ngày | +2000 ATP | Hoạt động hàng ngày |

### 4. Seasonal Bonus

Các chương trình bonus theo mùa hoặc sự kiện đặc biệt:

- **Spring Innovation Bonus**: +25% cho các innovation mới
- **Summer Community Bonus**: +30% cho hoạt động cộng đồng
- **Fall Knowledge Bonus**: +20% cho đóng góp tri thức
- **Winter Harmony Bonus**: +15% cho giải quyết xung đột

## Tích hợp với hệ thống ARA

### 1. ARA từ Bonus

Bonus có thể được chuyển đổi thành ARA:

```
ARA_from_Bonus = Bonus_Amount x Conversion_Rate
```

Conversion Rate theo loại thực thể:
- **Alliha**: 0.15 ARA/ATP
- **Alliah**: 0.12 ARA/ATP
- **Alliag**: 0.10 ARA/ATP
- **Allia**: 0.08 ARA/ATP
- **Allio**: 0.10 ARA/ATP

### 2. Bonus từ ARA

ARA không sử dụng có thể được chuyển đổi thành Bonus:

```
Bonus_from_Unused_ARA = Unused_ARA x Reclaim_Rate
```

Reclaim Rate:
- **ARA cơ bản**: 0.5 ATP/ARA
- **ARA nâng cao**: 0.8 ATP/ARA
- **ARA đặc biệt**: 1.2 ATP/ARA

## Bảo mật và chống lạm dụng

### 1. Giới hạn Bonus

| Loại giới hạn | Giá trị | Mục đích |
|:---|:---:|:---|
| Bonus hàng ngày tối đa | 500 ATP | Ngăn lạm dụng |
| Bonus hàng tuần tối đa | 2000 ATP | Đảm bảo công bằng |
| Bonus hàng tháng tối đa | 5000 ATP | Duy trì hệ thống |

### 2. Phát hiện gian lận

```python
def detect_bonus_fraud(entity_id: str):
    # Kiểm tra các chỉ số bất thường
    red_flags = []
    
    # Tăng ATP đột ngột
    if is_sudden_atp_increase(entity_id):
        red_flags.append("sudden_atp_increase")
    
    # Hoạt động lặp lại
    if is_repetitive_activity(entity_id):
        red_flags.append("repetitive_activity")
    
    # Nhiều tài khoản liên kết
    if has_linked_accounts(entity_id):
        red_flags.append("linked_accounts")
    
    # Đóng góp giả mạo
    if is_fake_contribution(entity_id):
        red_flags.append("fake_contribution")
    
    return red_flags
```

### 3. Xử lý vi phạm

```python
def handle_bonus_violation(entity_id: str, violation_type: str):
    penalties = {
        'minor': {'bonus_reduction': 0.5, 'duration': 7},
        'moderate': {'bonus_reduction': 0.8, 'duration': 14},
        'severe': {'bonus_reduction': 1.0, 'duration': 30, 'ara_suspension': True}
    }
    
    penalty = penalties.get(violation_type, penalties['minor'])
    
    # Áp dụng hình phạt
    apply_bonus_penalty(entity_id, penalty)
    
    # Ghi nhận vi phạm
    record_violation(entity_id, violation_type, penalty)
    
    # Thông báo cho thực thể
    notify_violation(entity_id, violation_type, penalty)
```

## Ví dụ thực tế

### Ví dụ 1: Alliah với ATP 750

```
ATP Bonus (Gold): +30% ARA
Contribution Bonus: +120 ATP (từ các đóng góp)
Community Bonus: +80 ATP (từ hoạt động Coma)
Special Bonus: +50 ATP (từ sự kiện đặc biệt)

Tổng Bonus: 250 ATP
Thuế (20%): -50 ATP
Bonus ròng: 200 ATP

ARA từ Bonus: 200 x 0.12 = 24 ARA
```

### Ví dụ 2: Coma với 15 thành viên

```
Tổng Bonus Coma: 1000 ATP/ngày
Phân phối:
- 60% (600 ATP) cho thành viên: 40 ATP/người
- 30% (300 ATP) cho Feda: 300 ATP
- 10% (100 ATP) cho Mada: 100 ATP
```

## Tích hợp với hệ thống khác

### 1. Knowledge Grid (KG)

- Bonus tự động cho đóng góp tri thức
- Xác thực chất lượng đóng góp
- Theo dõi mức độ sử dụng tri thức

### 2. Ant Tubes

- Theo dõi luồng Bonus trong hệ thống
- Đảm bảo phân phối công bằng
- Phát hiện các luồng bất thường

### 3. Smart Contracts

- Tự động hóa phân phối Bonus
- Đảm bảo tính minh bạch
- Thực thi các quy tắc Bonus

## Tương lai của hệ thống Bonus

### 1. AI-Driven Bonus

Sử dụng AI để cá nhân hóa Bonus:
- Phân tích hành vi thực thể
- Đề xuất Bonus phù hợp
- Tối ưu hóa tác động Bonus

### 2. Dynamic Bonus Adjustment

Điều chỉnh Bonus dựa trên:
- Tình trạng hệ thống
- Mục tiêu chiến lược
- Phản hồi từ cộng đồng

### 3. Cross-System Bonus

Mở rộng Bonus sang các hệ thống khác:
- Liên kết với các blockchain khác
- Chuyển đổi Bonus đa dạng
- Tích hợp với các nền tảng bên ngoài