# Biza Module (Cosda Module) - Fractal Naming Canon

**Authority:** CSA (Chief System Architect)  
**Status:** Canon  
**Version:** 1.0.0  
**Date:** 2026-03-16  
**Language:** AIL (Alliance Intent Language) - vi-85 + en core terms

---

## 📖 Tóm lược (Executive Summary)

Trong kiến trúc phân cấp Fractal của Cosda Ecosystem, **Biza module** (một thành phần của Mada - Macro Decentralized Alliance) được gọi là **Coda** (Community Decentralized Actors).

---

## 🏛️ Phân cấp Thẩm quyền (Fractal Hierarchy Map)

```yaml
Cấp độ Macro → Micro:
  Cosda (Civilization OS):
    bản_chất: Nation / Sovereign
    phạm_vi: Unidina, Sodina
    
  Mada (Macro Decentralized Alliance):
    bản_chất: State / Sector / DAO 2.0
    phạm_vi: Biza (Business), Banka (Finance), Marda (Market)
    
  Coda (Community Decentralized Actors):
    bản_chất: Community / City / Cluster
    phạm_vi: Nhóm thực thể kinh doanh/cộng đồng (Biza-module)
    vai_trò: Layer trung gian giữa Mada và Rosa
    
  Rosa (Runtime OS for Allia):
    bản_chất: Individual Node / Device
    phạm_vi: Personal Engine / Reality Reactor
    
  Reda (Modern App):
    bản_chất: Application Layer
    phạm_vi: Các module thực thi cụ thể trên Rosa
    
  Hyda (Modern Mini-App):
    bản_chất: Mini Program / Reda Module
    phạm_vi: Execution cluster nhỏ hơn Reda
```

---

## 🧩 Định nghĩa Chi tiết (Detailed Definitions)

### Coda (Community Decentralized Actors)

**RFN:** `cosda.org.coda`  
**Type:** Allio (Alliance Organization)

#### Bản chất (Essence)
Coda là tầng **Cluster/Community** nằm giữa Mada (DAO/State) và Rosa (Individual Node). Đây là nơi các Actor tập hợp lại thành cộng đồng để thực thi các chính sách từ Mada.

#### Vai trò (Roles)
1. **Hợp lực (Synergy):** Nhiều Rosa Nodes (cá nhân) kết nối lại tạo thành một Coda
2. **Cầu nối Thẩm quyền (Authority Bridge):**
   - Mada ban hành **ghook** (governance hook - luật)
   - Coda diễn giải thành **khook** (knowledge hook - tri thức/blueprint)
   - Rosa thực thi bằng **ahook/hook** (action/execution hook)
3. **Đơn vị Quản trị Cơ sở:** Quản lý nhóm Actors trong cùng một domain (kinh doanh, tài chính, thị trường)

#### Ví dụ Cụ thể

**Biza-Coda:**
- Một hệ thống ERP như Odoo sau khi teleport vào Cosda sẽ trở thành một **Biza-Coda**
- Quản lý các Actor trong domain kinh doanh (Alliah - human, Alliab - business)

**Banka-Coda:**
- Một hệ thống ngân hàng số/fintech trở thành **Banka-Coda**
- Quản lý các Actor trong domain tài chính

**Marda-Coda:**
- Một marketplace/exchange trở thành **Marda-Coda**
- Quản lý các Actor trong domain thị trường

---

## 📊 Cấu trúc Biza (Business Mada)

```yaml
Biza (Macro Alliance):
  level: Mada (State/Sector)
  type: Business DAO
  
  structure:
    - Coda_1: # Biza-Coda thứ nhất
        name: "Enterprise ERP Cluster"
        actors: [Alliah, Alliab, Alliag]
        rosa_nodes: 150+
        
    - Coda_2: # Biza-Coda thứ hai  
        name: "SME Management Cluster"
        actors: [Alliab, Alliag]
        rosa_nodes: 50+
        
    - Coda_N: # Biza-Coda thứ N
        name: "Startup Incubator Cluster"
        actors: [Alliab, Alliag, Alliat]
        rosa_nodes: 20+
```

---

## 🔄 Mạch Tích hợp (Integration Flow)

### Odoo Runtime trong Cấu trúc Mới

```yaml
Odoo_Teleported:
  level: Coda (Biza-module)
  
  layers:
    Soul (Python):
      location: Coda
      role: Điều phối logic cho nhóm doanh nghiệp
      
    Core (Rust):
      location: Rosa Node
      role: Thực thi công việc với bảo mật Reactor
      binding: Mỗi nhân viên = 1 Rosa Node
      
    Surface (Dart):
      location: Reda/Hyda
      role: Giao diện hiển thị trên thiết bị cá nhân
      target: Desktop/Mobile/Web
```

---

## 🎯 Nguyên tắc Đặt tên (Naming Principles)

### Quy tắc Fractal
1. **Cosda** = Civilization-level (Quốc gia)
2. **Mada** = State-level (Bang/Tỉnh/Sector)
3. **Coda** = Community-level (Cộng đồng/Thành phố/Cluster) ← **Biza module ở đây**
4. **Rosa** = Individual-level (Cá nhân/Thiết bị)
5. **Reda/Hyda** = Application-level (Ứng dụng/Module)

### Tại sao Coda?
- **Co-** (Cùng nhau, Community)
- **-da** (Decentralized Alliance/Actors)
- Ngữ nghĩa: Nhóm Actor phi tập trung cùng hợp tác trong một cộng đồng
- Phù hợp với vị trí trung gian giữa Mada (macro policy) và Rosa (micro execution)

---

## 📐 S-B3R Framework tại Coda

**S-B3R:** Share - Benefit, Risk, Responsibility, Reputation

Coda kế thừa S-B3R từ Mada (parent) và phân phối xuống Rosa (children):

```yaml
Ownership_Chain:
  Mada (Parent):
    owns: Coda policies, governance rules
    controls: Resource allocation, tax rates
    
  Coda (Property):
    operates: Community execution
    shares: Benefits và Risks với member Rosas
    responsible: Báo cáo thẩm quyền lên Mada
    reputation: Tích luỹ từ hành động của Rosa members
    
  Rosa (Leaf):
    executes: Individual tasks
    receives: Benefits từ Coda
    bears: Risks và Responsibilities cá nhân
```

---

## 🚀 Khuyến nghị Triển khai (Implementation Recommendations)

### Khi Teleport một hệ thống vào Cosda:

1. **Xác định Cấp độ:**
   - Hệ thống cần quản lý bao nhiêu users? 
   - Nếu 20-500 users → **Coda**
   - Nếu 500-10,000 users → **Mada** (có nhiều Coda)
   - Nếu 10,000+ users → **Cosda-level** (federation of Madas)

2. **Chọn Domain:**
   - Business logic → **Biza-Coda**
   - Financial services → **Banka-Coda**
   - Marketplace/Trading → **Marda-Coda**

3. **Thiết lập Cấu trúc:**
   ```
   Mada (Biza)
     └─→ Coda (Enterprise ERP)
         ├─→ Rosa (CEO Node)
         ├─→ Rosa (CFO Node)
         ├─→ Rosa (Employee_1 Node)
         └─→ Rosa (Employee_N Node)
   ```

---

## 📚 Thuật ngữ Liên quan (Related Terms)

| Term | Level | Definition |
|------|-------|------------|
| Cosda | Macro | Civilization OS - National level |
| Mada | Meso | Macro Decentralized Alliance - State level |
| Coda | Cluster | Community Decentralized Actors - City/Community level |
| Rosa | Micro | Runtime OS for Allia - Individual device |
| Reda | Nano | Modern App - Application layer |
| Hyda | Sub-Nano | Modern Mini-App - Mini program |

---

## ✅ Kết luận (Conclusion)

**Biza module (Cosda module) được gọi là Coda** (Community Decentralized Actors).

Đây là tầng **cluster/community** nằm giữa Mada (governance) và Rosa (execution), đóng vai trò cầu nối then chốt để chuyển hoá ghook (luật) thành khook (tri thức) cho các Rosa Nodes thực thi.

---

**Status:** ✅ Canon Approved  
**Authority:** CSA (Chief System Architect)  
**Endorsement:** CGE (Chief Governance Executive)
