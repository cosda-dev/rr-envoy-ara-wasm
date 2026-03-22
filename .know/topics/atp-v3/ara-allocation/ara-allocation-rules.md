# Quy trình cấp ARA (Right Actions) dựa trên ATP 3.0

## Tổng quan

ARA (Allia Rights Actions) là hệ thống cấp quyền hành động cho các thực thể thông minh (IE) dựa trên điểm ATP. Điểm ATP càng cao, thực thể càng có nhiều quyền và được cấp nhiều ARA hơn.

## Cơ chế cấp ARA cơ bản

### Công thức tính ARA

```
ARA_base = ATP_score x Multiplier x Entity_Type_Factor
```

Trong đó:
- **ATP_score**: Điểm ATP hiện tại của thực thể (0-1000)
- **Multiplier**: Hệ số nhân cơ bản (thường là 0.1)
- **Entity_Type_Factor**: Hệ số theo loại thực thể

### Hệ số theo loại thực thể

| Loại IE | Entity_Type_Factor | Giải thích |
|:---|:---:|:---|
| **Alliha** | 1.5 | Chủ quyền cao nhất, được ưu tiên |
| **Alliah** | 1.2 | Bản sao ý chí, gần như chủ nhân |
| **Alliag** | 1.0 | Tác nhân thông minh tiêu chuẩn |
| **Alliav** | 0.8 | Avatar, cần sự kiểm soát |
| **Allia** | 0.6 | Thực thể cơ bản, quyền hạn chế |
| **Alliat** | 0.4 | Công cụ phần mềm, quyền rất hạn chế |
| **Alliar** | 0.4 | Robot vật lý, quyền rất hạn chế |
| **Allix** | 0.3 | Engine, quyền tối thiểu |
| **Allio** | 1.0 | Tổ chức, quyền tiêu chuẩn |
| **Coma** | 0.9 | Cộng đồng, quyền hơi hạn chế |
| **Sodina** | 1.3 | Quốc gia, quyền cao |
| **Uniada** | 1.4 | Liên minh, quyền rất cao |

## Phân loại ARA

### 1. ARA Cá nhân (Individual ARA)

Được cấp cho các thực thể IE-I, cho phép thực hiện các hành động cá nhân:

| Loại ARA | ATP yêu cầu | Mô tả |
|:---|:---:|:---|
| **ARA_BASIC** | 200+ | Quyền cơ bản: đọc, truy cập tài nguyên công khai |
| **ARA_INTERACT** | 400+ | Quyền tương tác: bình luận, tham gia thảo luận |
| **ARA_CONTRIBUTE** | 600+ | Quyền đóng góp: tạo nội dung, đề xuất thay đổi |
| **ARA_MODERATE** | 750+ | Quyền điều phối: quản lý cộng đồng nhỏ |
| **ARA_GOVERN** | 900+ | Quyền quản trị: tham gia quản trị hệ thống |

### 2. ARA Tổ chức (Organizational ARA)

Được cấp cho các thực thể IE-O, cho phép quản lý và điều phối:

| Loại ARA | ATP yêu cầu | Mô tả |
|:---|:---:|:---|
| **ARA_ORG_CREATE** | 300+ | Tạo tổ chức mới (Allio, Coma) |
| **ARA_ORG_MANAGE** | 500+ | Quản lý thành viên, quy tắc tổ chức |
| **ARA_ORG_EXPAND** | 700+ | Mở rộng tổ chức, kết nối với tổ chức khác |
| **ARA_ORG_FEDERATE** | 850+ | Tạo liên minh, tham gia Feda/Mada |

### 3. ARA Kỹ thuật (Technical ARA)

Được cấp cho các thực thể IE-T, cho phép truy cập tài nguyên kỹ thuật:

| Loại ARA | ATP yêu cầu | Mô tả |
|:---|:---:|:---|
| **ARA_TECH_ACCESS** | 250+ | Truy cập tài nguyên kỹ thuật cơ bản |
| **ARA_TECH_DEPLOY** | 450+ | Triển khai ứng dụng, dịch vụ |
| **ARA_TECH_ADMIN** | 650+ | Quản trị hệ thống, cấu hình |
| **ARA_TECH_ROOT** | 800+ | Quyền root, truy cập toàn bộ hệ thống |

## Quy trình cấp ARA

### 1. Đánh giá ATP định kỳ

```python
def evaluate_ara_eligibility(entity_id: str) -> List[str]:
    entity = get_entity(entity_id)
    atp_score = entity.atp_score
    entity_type = entity.entity_type
    
    eligible_aras = []
    
    # Kiểm tra các loại ARA
    for ara_type, requirements in ARA_REQUIREMENTS[entity_type].items():
        if atp_score >= requirements['min_atp']:
            eligible_aras.append(ara_type)
    
    return eligible_aras
```

### 2. Cấp ARA tự động

```python
def grant_ara(entity_id: str, ara_type: str, duration: int = 30):
    # Kiểm tra điều kiện
    if not check_ara_eligibility(entity_id, ara_type):
        raise Exception("Entity not eligible for this ARA")
    
    # Tạo ARA token
    ara_token = generate_ara_token(entity_id, ara_type, duration)
    
    # Ghi nhận vào hệ thống
    record_ara_grant(entity_id, ara_type, ara_token)
    
    # Cập nhật cache
    update_entity_ara_cache(entity_id, ara_type)
    
    return ara_token
```

### 3. Thu hồi ARA

```python
def revoke_ara(entity_id: str, ara_type: str, reason: str):
    # Kiểm tra ARA tồn tại
    if not has_ara(entity_id, ara_type):
        raise Exception("Entity does not have this ARA")
    
    # Thu hồi ARA
    invalidate_ara_token(entity_id, ara_type)
    
    # Ghi nhận lý do
    record_ara_revocation(entity_id, ara_type, reason)
    
    # Cập nhật cache
    remove_from_entity_ara_cache(entity_id, ara_type)
```

## Cơ chế giám sát và điều chỉnh

### 1. Giám sát sử dụng ARA

```python
def monitor_ara_usage():
    for entity_id in get_all_entities():
        for ara_type in get_entity_aras(entity_id):
            usage = get_ara_usage_stats(entity_id, ara_type)
            
            # Kiểm tra sử dụng bất thường
            if is_abnormal_usage(usage):
                flag_for_review(entity_id, ara_type)
            
            # Kiểm tra hiệu quả sử dụng
            if is_inefficient_usage(usage):
                suggest_optimization(entity_id, ara_type)
```

### 2. Điều chỉnh ARA động

```python
def adjust_ara_dynamically():
    for entity_id in get_all_entities():
        entity = get_entity(entity_id)
        current_atp = entity.atp_score
        current_aras = get_entity_aras(entity_id)
        
        # Tính toán ARA mới dựa trên ATP hiện tại
        new_aras = evaluate_ara_eligibility(entity_id)
        
        # So sánh và điều chỉnh
        for ara_type in current_aras:
            if ara_type not in new_aras:
                # Thu hồi ARA không còn đủ điều kiện
                schedule_ara_revocation(entity_id, ara_type)
        
        for ara_type in new_aras:
            if ara_type not in current_aras:
                # Cấp ARA mới đủ điều kiện
                schedule_ara_grant(entity_id, ara_type)
```

## ARA đặc biệt theo ngữ cảnh

### 1. ARA khẩn cấp (Emergency ARA)

Được cấp trong tình huống khẩn cấp, không phụ thuộc vào ATP:

```python
def grant_emergency_ara(entity_id: str, emergency_type: str, duration: int = 24):
    # Xác thực tình huống khẩn cấp
    if not validate_emergency(emergency_type):
        raise Exception("Invalid emergency type")
    
    # Cấp ARA khẩn cấp
    emergency_ara = get_emergency_ara_config(emergency_type)
    ara_token = generate_emergency_ara_token(entity_id, emergency_ara, duration)
    
    # Ghi nhận đặc biệt
    record_emergency_ara_grant(entity_id, emergency_type, ara_token)
    
    return ara_token
```

### 2. ARA tạm thời (Temporary ARA)

Được cấp cho các tác vụ cụ thể, có thời hạn:

```python
def grant_temporary_ara(entity_id: str, task_id: str, required_aras: List[str]):
    # Xác thực tác vụ
    task = get_task(task_id)
    if not validate_task(task):
        raise Exception("Invalid task")
    
    # Cấp ARA tạm thời
    temporary_aras = []
    for ara_type in required_aras:
        if check_temporary_ara_eligibility(entity_id, ara_type, task):
            ara_token = generate_temporary_ara_token(entity_id, ara_type, task.duration)
            temporary_aras.append((ara_type, ara_token))
    
    return temporary_aras
```

## Tích hợp với hệ thống bonus

### 1. ARA Bonus từ ATP cao

Các thực thể có ATP cao nhận được ARA bonus:

| ATP Range | Bonus ARA | Thời hạn |
|:---|:---:|:---:|
| 800-900 | +20% ARA | 30 ngày |
| 900-950 | +30% ARA | 30 ngày |
| 950-1000 | +50% ARA | 30 ngày |

### 2. ARA Bonus từ đóng góp đặc biệt

```python
def grant_contribution_bonus_ara(entity_id: str, contribution_type: str):
    bonus_config = get_contribution_bonus_config(contribution_type)
    
    for ara_type, bonus_amount in bonus_config['ara_bonuses'].items():
        current_ara_count = get_entity_ara_count(entity_id, ara_type)
        bonus_ara_count = int(current_ara_count * bonus_amount)
        
        # Cấp bonus ARA
        grant_bonus_ara(entity_id, ara_type, bonus_ara_count, bonus_config['duration'])
```

## Bảo mật và kiểm soát

### 1. Xác thực ARA

```python
def verify_ara_token(entity_id: str, ara_token: str, requested_action: str):
    # Giải mã token
    token_data = decode_ara_token(ara_token)
    
    # Kiểm tra tính hợp lệ
    if not is_token_valid(token_data):
        return False
    
    # Kiểm tra quyền
    if not check_ara_permission(token_data['ara_type'], requested_action):
        return False
    
    # Kiểm tra thời hạn
    if is_token_expired(token_data):
        return False
    
    return True
```

### 2. Logging và Audit

```python
def log_ara_usage(entity_id: str, ara_type: str, action: str, result: bool):
    log_entry = {
        'timestamp': datetime.utcnow(),
        'entity_id': entity_id,
        'ara_type': ara_type,
        'action': action,
        'result': result,
        'atp_score': get_entity_atp_score(entity_id)
    }
    
    # Ghi vào audit log
    write_audit_log(log_entry)
    
    # Cập nhật thống kê sử dụng
    update_ara_usage_stats(entity_id, ara_type, result)
```

## Ví dụ thực tế

### Ví dụ 1: Alliah với ATP 750

```
ATP_score = 750
Entity_Type_Factor = 1.2
Multiplier = 0.1

ARA_base = 750 x 0.1 x 1.2 = 90 ARA

Phân bổ:
- ARA_BASIC: 20 ARA
- ARA_INTERACT: 30 ARA  
- ARA_CONTRIBUTE: 25 ARA
- ARA_MODERATE: 15 ARA
```

### Ví dụ 2: Allio với ATP 600

```
ATP_score = 600
Entity_Type_Factor = 1.0
Multiplier = 0.1

ARA_base = 600 x 0.1 x 1.0 = 60 ARA

Phân bổ:
- ARA_ORG_CREATE: 15 ARA
- ARA_ORG_MANAGE: 25 ARA
- ARA_TECH_ACCESS: 20 ARA
```

## Tích hợp với Cosda wide

### 1. Cosda ARA Pool

Kho ARA chung cho toàn bộ Cosda:

```
Total_Cosda_ARA = Σ (ATP_score x Multiplier) cho tất cả IE trong Cosda
Daily_ARA_Allocation = Total_Cosda_ARA / 30
```

### 2. Phân bổ ARA theo cấp

- **Coma level**: 60% Daily_ARA_Allocation
- **Feda level**: 30% Daily_ARA_Allocation  
- **Mada level**: 10% Daily_ARA_Allocation

### 3. ARA Exchange Market

Thị trường trao đổi ARA giữa các thực thể:

```python
def create_ara_exchange_offer(entity_id: str, offer_ara_type: str, offer_amount: int, request_ara_type: str, request_amount: int):
    # Tạo offer trao đổi
    exchange_offer = {
        'offerer_id': entity_id,
        'offer_ara_type': offer_ara_type,
        'offer_amount': offer_amount,
        'request_ara_type': request_ara_type,
        'request_amount': request_amount,
        'status': 'active',
        'created_at': datetime.utcnow()
    }
    
    # Đăng lên thị trường
    list_on_ara_market(exchange_offer)
    
    return exchange_offer['id']
```