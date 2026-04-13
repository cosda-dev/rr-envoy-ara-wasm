# HRHE Part 2: Graph Compiler & Scheduler - Multi-Level Hook System

```yaml
header:
  id: AIL://hace.me.hrhe.graph-scheduler.v2
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "2.0.0"
  date: 2026-03-10
  
metadata:
  purpose: "Graph compiler & scheduler với multi-level hooks"
  integration: "c-x-r fractal path aware"
  levels: "Cosda → Rosa → Rada → Reda → Hyda → Allia"
```

---

## 🎯 MULTI-LEVEL HOOK ARCHITECTURE

### Hierarchy Overview

```yaml
hook_levels:
  
  level_1_cosda:
    scope: "Civilization-wide"
    authority: "T5 (Government)"
    location: "cosda/hooks/c/"
    examples:
      - "cosda.policy.carbon_tax@before"
      - "cosda.compliance.gdpr@after"
      
  level_2_rosa:
    scope: "Runtime OS"
    authority: "T4 (BigTech)"
    location: "rosa/hooks/c/"
    examples:
      - "rosa.scheduler.task_enqueue@before"
      - "rosa.memory.allocation@around"
      
  level_3_rada:
    scope: "Modern OS"
    authority: "T3 (Platform)"
    location: "rada/hooks/c/"
    examples:
      - "rada.window.create@before"
      - "rada.fs.file_open@after"
      
  level_4_reda:
    scope: "Modern App"
    authority: "T2 (Vendor)"
    location: "reda/hooks/c/"
    examples:
      - "reda.payment.charge@before"
      - "reda.analytics.track@after"
      
  level_5_hyda:
    scope: "Mini App"
    authority: "T1 (AIA/Dev)"
    location: "hyda/x/"
    examples:
      - "hyda.chatbot.reply@before"
      - "hyda.game.score@after"
      
  level_6_allia:
    scope: "Actor Executor"
    authority: "T0 (Instance)"
    location: "allia/{id}/hooks/"
    examples:
      - "allia.user123.work.process_order@before"
      - "allia.agent456.task.analyze@after"
```

---

## Part 1: Graph Compiler với c-x-r Awareness

### 1.1 Extended Graph Compiler

```rust
// me/hrhe/core/compiler.rs
pub struct GraphCompilerV2 {
    // Original fields
    caem: CAEM,
    
    // NEW: c-x-r aware
    canon_registry: CanonRegistry,      // /c hooks
    extends_registry: ExtendsRegistry,  // /x hooks
    runtime_cache: RuntimeCache,        // /r cache
}

impl GraphCompilerV2 {
    pub fn compile(&self, work: &Work) -> ExecutionPlan {
        // Step 1: Load hooks từ mọi levels
        let all_hooks = self.load_multi_level_hooks(work)?;
        
        // Step 2: Build graph với c-x-r paths
        let graph = self.build_cxr_aware_graph(work, all_hooks)?;
        
        // Step 3: Optimize
        let optimized = self.optimize_graph(graph)?;
        
        ExecutionPlan {
            work_id: work.id,
            graph: optimized,
            hook_count: all_hooks.len(),
        }
    }
    
    fn load_multi_level_hooks(&self, work: &Work) -> Result<Vec<Hook>> {
        let mut hooks = Vec::new();
        
        // Level 1: Cosda hooks (policy, compliance)
        hooks.extend(self.load_hooks_from_path(
            "cosda/hooks/c/",
            AuthorityLevel::T5,
        )?);
        
        // Level 2: Rosa hooks (OS scheduler, memory)
        hooks.extend(self.load_hooks_from_path(
            "rosa/hooks/c/",
            AuthorityLevel::T4,
        )?);
        
        // Level 3: Rada hooks (window, fs)
        if work.requires_rada() {
            hooks.extend(self.load_hooks_from_path(
                "rada/hooks/c/",
                AuthorityLevel::T3,
            )?);
        }
        
        // Level 4: Reda hooks (app-specific)
        hooks.extend(self.load_hooks_from_path(
            &format!("reda/{}/hooks/c/", work.reda_id),
            AuthorityLevel::T2,
        )?);
        
        // Level 5: Hyda hooks (mini-app drafts)
        if work.allow_experimental {
            hooks.extend(self.load_hooks_from_path(
                &format!("hyda/{}/hooks/x/", work.hyda_id),
                AuthorityLevel::T1,
            )?);
        }
        
        // Level 6: Allia hooks (actor-specific)
        hooks.extend(self.load_hooks_from_path(
            &format!("allia/{}/hooks/", work.actor_id),
            AuthorityLevel::T0,
        )?);
        
        Ok(hooks)
    }
}
```

---

## Part 2: Scheduler với Execution Slots

### 2.1 CAEM Execution Slots

```yaml
execution_slot:
  concept: "Slot = Work execution instance on CAEM"
  
  slot_structure:
    slot_id: "UUID"
    allia_id: "Actor executing the work"
    work: "Work definition"
    phases: "List of phases"
    hooks: "Resolved hook chain"
    
  lifecycle:
    claim: "Allia claims slot via Hello Protocol"
    bind: "Hooks bound to slot"
    execute: "Sequential execution"
    release: "Slot freed after completion"
```

### 2.2 Scheduler Implementation

```rust
// me/hrhe/core/scheduler.rs
pub struct WorkSchedulerV2 {
    caem: CAEM,
    slot_manager: SlotManager,
}

impl WorkSchedulerV2 {
    pub async fn schedule_work(&self, work: Work) -> Result<ExecutionSlot> {
        // Step 1: Claim execution slot on CAEM
        let slot = self.slot_manager.claim_slot(SlotRequest {
            allia_id: work.actor_id.clone(),
            work_type: work.work_type.clone(),
        }).await?;
        
        // Step 2: Resolve hooks từ mọi levels
        let hooks = self.resolve_multi_level_hooks(&work).await?;
        
        // Step 3: Build execution sequence
        let sequence = self.build_execution_sequence(work, hooks)?;
        
        // Step 4: Return bound slot
        Ok(ExecutionSlot {
            slot_id: slot.id,
            allia: work.actor_id,
            sequence,
            status: SlotStatus::Ready,
        })
    }
    
    fn resolve_multi_level_hooks(&self, work: &Work) -> Vec<Hook> {
        let mut resolved = Vec::new();
        
        // Priority order: T5 → T4 → T3 → T2 → T1 → T0
        for level in [
            HookLevel::Cosda,
            HookLevel::Rosa,
            HookLevel::Rada,
            HookLevel::Reda,
            HookLevel::Hyda,
            HookLevel::Allia,
        ] {
            let hooks_at_level = self.query_hooks_by_level(
                work,
                level,
            );
            resolved.extend(hooks_at_level);
        }
        
        // Sort by (stage, priority, hook_id)
        resolved.sort_by_key(|h| (h.stage, h.priority, h.id.clone()));
        
        resolved
    }
}
```

---

## Part 3: CAEM Integration - Allia Nodes

### 3.1 Allia Node Structure

```yaml
allia_node:
  id: "allia:user123"
  type: "Human Actor"
  
  ownership:
    owner: "user123"
    authority_level: "T0"
    
  residence:
    rosa_instance: "rosa://device789/user123"
    rada_window: "rada://window_main"
    reda_app: "reda://ecommerce.app/user123"
    
  hooks:
    personal: "allia/user123/hooks/"
    inherited:
      - "from: reda.ecommerce"
      - "from: rada.desktop"
      - "from: rosa.scheduler"
      
  execution_slots:
    current: []
    history: "allia/user123/r/execution_log"
```

### 3.2 Node Interaction on CAEM

```rust
// CAEM node interaction
pub struct AlliaNode {
    id: String,
    actor_type: ActorType,
}

impl AlliaNode {
    pub async fn execute_work(&self, work: Work) -> Result<WorkResult> {
        // Step 1: Claim slot
        let slot = caem.claim_execution_slot(self.id.clone(), work.id)?;
        
        // Step 2: Load hooks từ c-x-r paths
        let hooks = self.load_hooks_cascade()?;
        //   1. cosda/hooks/c/
        //   2. rosa/hooks/c/
        //   3. reda/hooks/c/
        //   4. allia/{id}/hooks/
        
        // Step 3: Execute với HRHE
        let result = hrhe.execute_work_with_hooks(
            work,
            hooks,
            slot,
        ).await?;
        
        // Step 4: Release slot
        caem.release_slot(slot.id)?;
        
        Ok(result)
    }
}
```

---

## Part 4: Hook Mode Classification

### 4.1 Hook Modes (Chế độ hooks)

```yaml
hook_modes:
  
  addon:
    name: "Add-on Mode"
    purpose: "Thêm phụ kiện, tính năng mới"
    example: "Thêm fraud detection vào payment"
    stage: "before"
    can_modify: true
    
  redirect:
    name: "Redirect Mode"
    purpose: "Điều hướng logic execution"
    example: "Premium users → fast queue"
    stage: "before"
    can_modify: true
    can_cancel: true
    
  augment:
    name: "Augment Mode"
    purpose: "Mở rộng/tăng cường tính năng"
    example: "Add cache layer to search"
    stage: "around"
    can_modify: true
    
  security:
    name: "Security Mode"
    purpose: "Tăng cường bảo mật ASC"
    example: "Add encryption to data storage"
    stage: "before / after"
    can_modify: false
    
  authority:
    name: "Authority Mode"
    purpose: "Hiệu chỉnh ARA (Actor Right Actions)"
    example: "Check role before admin action"
    stage: "before"
    can_cancel: true
    
  monitor:
    name: "Monitor Mode"
    purpose: "Quan sát, logging, metrics"
    example: "Track execution time"
    stage: "around"
    can_modify: false
```

### 4.2 Mode Declaration in Hook

```yaml
# Hook với mode declaration
hook:
  id: "vendor.fraud_detection"
  mode: "addon"  # NEW
  target: "afn:payment.charge.exec"
  stage: "before"
  
  behavior:
    modify_input: true
    can_cancel: true
    side_effects: ["emit_alert", "log_attempt"]
```

---

## Part 5: FES (Fractal Engine Structure) Adjustment

### 5.1 FES với c-x-r Integration

```yaml
fes_v2:
  principle: "Mọi Engine/Allia có cấu trúc c-x-r"
  
  structure:
    dna/:
      location: "Allia DNA, không thay đổi"
      
    core/:
      c/: "Canon implementations"
      x/: "Experimental features"
      r/: "Runtime state"
      
    io/:
      c/: "Production I/O handlers"
      x/: "Draft protocols"
      r/: "Connection cache"
      
    x/:
      plg/: "Plugins (vendor)"
      adt/: "Adapters (vendor)"
      hok/: "Hooks (vendor + AIA)"
      wid/: "Widgets (vendor)"
      pkg/: "Packages (vendor)"
      
    manifest.ail:
      structure: "c-x-r aware manifest"
```

### 5.2 Example: Payment Engine với FES v2

```yaml
payment_engine:
  location: "rosa/engines/payment/"
  
  structure:
    dna/:
      parent: "engine.base"
      trait: "Transactional"
      
    core/:
      c/:
        - charge.rs        # CEP
        - refund.rs        # CEP
      x/:
        - apple_pay.rs     # NEP (draft)
      r/:
        - sessions/
        - cache/
        
    io/:
      c/:
        - stripe_api.rs
        - paypal_api.rs
      x/:
        - crypto_payment.rs  # Draft
        
    x/:
      hok/:
        - fraud_detection.rs
        - loyalty_check.rs
        
    manifest.ail
```

---

## Part 6: CAEM Complete Specification

### 6.1 CAEM Structure

```yaml
caem_complete:
  
  nodes:
    allia_nodes:
      type: "Actor (Human/Agent/Robot/Org)"
      properties:
        - actor_id
        - authority_level
        - residence_path
        - hooks_path
        
    feature_nodes:
      type: "RFN/AFN Feature"
      properties:
        - feature_address
        - c_path
        - x_path
        - r_path
        
    hook_nodes:
      type: "Hook"
      properties:
        - hook_id
        - mode
        - target
        - priority
        
  edges:
    executes:
      from: "Allia"
      to: "Feature"
      label: "Executes work"
      
    intercepts:
      from: "Hook"
      to: "Feature"
      label: "Intercepts execution"
      
    inherits:
      from: "Allia"
      to: "Hook"
      label: "Inherits hooks from level"
```

### 6.2 CAEM Query Examples

```rust
// Query 1: Get all hooks for Allia
let hooks = caem.query(
    "SELECT * FROM hooks 
     WHERE allia_id = ? OR level IN (cosda, rosa, reda)",
    &[allia_id]
);

// Query 2: Get execution slots for work type
let slots = caem.query(
    "SELECT * FROM execution_slots
     WHERE work_type = ? AND status = 'active'",
    &["process_order"]
);

// Query 3: Get hook cascade for feature
let cascade = caem.query(
    "SELECT h.* FROM hooks h
     JOIN inheritance i ON h.level = i.level
     WHERE i.allia = ? AND h.target = ?
     ORDER BY h.level DESC, h.priority ASC",
    &[allia_id, feature_afn]
);
```

---

*HRHE Part 2 Complete - Multi-Level Hook System*

*Token limit approaching - Part 3 next session*

*CSA - 2026-03-10*
