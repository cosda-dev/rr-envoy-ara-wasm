# NAP: Nano Artifact Particles - Sovereign Simplicity Protocol

```yaml
header:
  id: AIL://hace.infra.core.nap.sovereign-simplicity.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-10
  authority: CGE_EXECUTIVE_ORDER
  
metadata:
  purpose: "Chiến lược Sovereign Simplicity - c-x-r Fractal Path"
  principle: "Hello Protocol - Định danh trước, phức tạp sau"
  strategy: "Cắm cờ nhanh (stake claim) trên CAEM"
```

---

## 🎯 TRIẾT LÝ CỐT LÕI

### Sovereign Simplicity (Đơn giản hóa có chủ quyền)

```yaml
core_philosophy:
  problem: "Xây lâu đài ngay → chậm, phức tạp, dễ sai"
  solution: "Cắm cột mốc trước → nhanh, đơn giản, có chủ quyền"
  
  metaphor:
    traditional: "Xây nhà hoàn chỉnh rồi mới có địa chỉ"
    sovereign: "Cắm cờ có địa chỉ ngay, xây nhà từ từ"
    
  execution:
    step_1: "Mọi Node chỉ nói: 'Hello, I am [NAME]'"
    step_2: "Chiếm slot trên CAEM"
    step_3: "Sau đó mới đắp logic vào /x"
```

---

## Part 1: c-x-r FRACTAL PATH

### 1.1 Cấu trúc Universal cho mọi Node

```yaml
cxr_structure:
  principle: "Mọi thực thể (Allia/APE/Engine) đều có 3 lớp"
  
  c_canon:
    path: "/c"
    name: "Canon / Release"
    purpose: "DNA gốc, mã nguồn production"
    authority: "NKC approved, HI reviewed"
    mutability: "LOCKED sau khi release"
    content:
      - "Core logic (.rs files)"
      - "RFN/AFN implementations"
      - "Sealed artifacts (.wasm, .so)"
      
  x_extends:
    path: "/x"
    name: "eXtends / Draft"
    purpose: "Workspace cho AIA/Dev thử nghiệm"
    authority: "Draft, chờ HI approve"
    mutability: "EDITABLE"
    content:
      - "Experimental features"
      - "Hook implementations"
      - "Plugin prototypes"
      
  r_runtime:
    path: "/r"
    name: "Runtime / Resources"
    purpose: "Artifacts thực thi, cache, config"
    authority: "Runtime-generated"
    mutability: "EPHEMERAL"
    content:
      - "Session tokens (.atk)"
      - "Runtime cache"
      - "Temp files"
```

### 1.2 Ví dụ cụ thể - Rada Mini

```yaml
rada_structure:
  location: "rosa/rada/"
  
  directory_tree: |
    rada/
    ├── c/                    # Canon/Release
    │   ├── main.rs          # Entry point
    │   ├── core/
    │   │   ├── scheduler.rs
    │   │   └── memory.rs
    │   └── manifest.ail
    │
    ├── x/                    # eXtends/Draft
    │   ├── rcs_validation/  # Sodina thử nghiệm
    │   ├── new_scheduler/   # Feature mới
    │   └── hooks/
    │
    └── r/                    # Runtime
        ├── session.atk      # Atrust token
        ├── cache/
        └── logs/
```

---

## Part 2: HELLO PROTOCOL

### 2.1 IPO Nguyên tử (Atomic IPO)

**Mọi RFN/AFN khi khởi tạo CHỈ làm 1 việc**:

```rust
// c/main.rs
fn main() {
    // Input: Activation signal
    
    // Pass: Identity declaration
    println!("Hello, I am rada.core.v1");
    
    // Output: Ready state
    return_status(Status::Ready);
}
```

### 2.2 Hello Protocol Specification

```yaml
hello_protocol:
  format: "Hello, I am [RFN/AFN]"
  
  components:
    greeting: "Hello"
    identity: "I am"
    address: "[engine].[module].[feature].[version]"
    
  examples:
    - "Hello, I am royda.scheduler.v2"
    - "Hello, I am payment.stripe.charge.v1"
    - "Hello, I am vector.search.query.v3"
    
  requirements:
    timing: "< 10ms từ activation"
    output: "Stdout + CAEM registration"
    state: "Set to Ready"
```

### 2.3 CAEM Registration Flow

```rust
// Hello Protocol implementation
pub fn hello_init(rfn: &str) -> Result<()> {
    // Step 1: Declare identity
    let message = format!("Hello, I am {}", rfn);
    log::info!("{}", message);
    
    // Step 2: Register to CAEM
    caem::register_node(Node {
        id: rfn.to_string(),
        type: NodeType::Feature,
        status: NodeStatus::Ready,
        timestamp: Utc::now(),
    })?;
    
    // Step 3: Return ready
    Ok(())
}
```

**Tại sao quan trọng?**
```yaml
benefits:
  speed: "Khởi tạo < 10ms, không load logic phức tạp"
  claim: "Chiếm slot trên CAEM ngay lập tức"
  discovery: "Mọi Node đều visible cho FAN query"
  lazy_load: "Logic phức tạp load sau khi cần"
```

---

## Part 3: NAP (Nano Artifact Particles)

### 3.1 Particle Taxonomy

```yaml
nap_categories:
  
  LIP:
    name: "Logic Intent Particle"
    description: "Hạt ý định logic - đã kiểm duyệt AIA"
    status: "REVIEWED"
    format: ".lip"
    authority: "AIA Experts"
    use_case: "Business logic, workflow definitions"
    
  KIP:
    name: "Knowledge Insight Particle"
    description: "Hạt tri thức - đã verify thực tế"
    status: "VERIFIED"
    format: ".kip"
    authority: "Domain Experts"
    use_case: "Domain knowledge, best practices"
    
  NEP:
    name: "Nano Execute Particle"
    description: "Hạt thực thi - chưa seal"
    status: "DRAFT"
    format: ".nep / .rs"
    authority: "Developer"
    use_case: "Draft code, experimental features"
    
  CEP:
    name: "Crystallized Execute Particle"
    description: "Hạt thực thi đã seal"
    status: "SEALED"
    format: ".cep / .wasm / .so"
    authority: "NKC + HI"
    use_case: "Production code, immutable artifacts"
    
  MAP:
    name: "Media Artifact Particle"
    description: "Hạt media để HI xem"
    status: "DISPLAY"
    format: ".map / .png / .jpg"
    authority: "Visual Designer"
    use_case: "Diagrams, screenshots, documentation"
    
  DAP:
    name: "Decoration Artifact Particle"
    description: "Hạt trang trí UI"
    status: "SURFACE"
    format: ".dap / .svg / .css"
    authority: "UI Designer"
    use_case: "Icons, animations, themes"
```

### 3.2 Particle Lifecycle

```yaml
particle_flow:
  
  creation:
    NEP: "Developer tạo trong /x"
    LIP: "AIA Expert review NEP → LIP"
    KIP: "Domain Expert validate → KIP"
    
  promotion:
    NEP → CEP: "HI approve → seal → move to /c"
    LIP → workflow: "Integrate vào CAEM"
    KIP → knowledge_base: "Archive vào Knowledge Arena"
    
  deployment:
    CEP: "Deploy to production"
    MAP: "Display in documentation"
    DAP: "Apply in UI themes"
```

---

## Part 4: Boilerplate Templates

### 4.1 Rada (Rust) Boilerplate

```rust
// Template: rosa/templates/rada_boilerplate/c/main.rs

use std::time::Instant;

pub struct RadaNode {
    rfn: String,
}

impl RadaNode {
    pub fn new(rfn: &str) -> Self {
        Self {
            rfn: rfn.to_string(),
        }
    }
    
    /// Hello Protocol - IPO Atomic
    pub fn init(&self) -> Result<(), Box<dyn std::error::Error>> {
        let start = Instant::now();
        
        // Input: Activation
        
        // Pass: Identity declaration
        println!("Hello, I am {}", self.rfn);
        
        // Register to CAEM
        caem::register_node(caem::Node {
            id: self.rfn.clone(),
            type_: caem::NodeType::Feature,
            status: caem::NodeStatus::Ready,
            timestamp: chrono::Utc::now(),
        })?;
        
        // Output: Ready
        let elapsed = start.elapsed();
        assert!(elapsed.as_millis() < 10, "Hello protocol > 10ms");
        
        Ok(())
    }
}

fn main() {
    let node = RadaNode::new("rada.core.v1");
    node.init().expect("Hello protocol failed");
}
```

### 4.2 Reda (Dart) Boilerplate

```dart
// Template: rosa/templates/reda_boilerplate/c/main.dart

class RedaNode {
  final String afn;
  
  RedaNode(this.afn);
  
  /// Hello Protocol - IPO Atomic
  Future<void> init() async {
    final stopwatch = Stopwatch()..start();
    
    // Input: Activation
    
    // Pass: Identity declaration
    print('Hello, I am $afn');
    
    // Register to CAEM
    await caem.registerNode(CaemNode(
      id: afn,
      type: NodeType.feature,
      status: NodeStatus.ready,
      timestamp: DateTime.now(),
    ));
    
    // Output: Ready
    stopwatch.stop();
    assert(stopwatch.elapsedMilliseconds < 10, 'Hello protocol > 10ms');
  }
}

void main() async {
  final node = RedaNode('reda.ui.v1');
  await node.init();
}
```

---

*NAP Sovereign Simplicity v1 - Part 1/2*

*CGE Executive Order - CSA Implementation*

*2026-03-10*
