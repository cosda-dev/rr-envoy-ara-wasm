# HRHE: Hook Runtime Execution Engine - Actor Executor Integration

```yaml
header:
  id: AIL://hace.me.hrhe.architecture.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Hook execution engine cho Actor workload (work→phases→tasks)"
  critical_difference: "NOT web UI hooks - này là production execution hooks"
  integration: "Allia/APE/Engine executor pipeline"
```

---

## 🎯 Core Concept: Actor Execution Hooks

### KHÔNG PHẢI Web UI Hooks

```yaml
wrong_model_drupal_laravel:
  purpose: "Modify HTML before display"
  example: "hook_page_alter(&$page)"
  execution: "Synchronous, render-time"
  
correct_model_cosda:
  purpose: "Intercept work execution in Actor pipeline"
  example: "hook:royda.scheduler.before_enqueue@work"
  execution: "Async, workload-time"
  context: "Production tasks, not UI rendering"
```

### Actor Execution Pipeline

```yaml
actor_executor:
  allia: "Alliance Actor (user/agent/robot/org)"
  ape: "Application Program Entity"
  engine: "Compute Engine"
  
  execution_model:
    work: "Đơn vị công việc cấp cao (e.g., process_order)"
    phases: "Giai đoạn thực thi (e.g., validate, execute, commit)"
    tasks: "Tác vụ nhỏ (e.g., check_inventory, charge_card)"
```

**Hook intercepts execution AT work/phases/tasks level**:
```
Work: process_order
  ↓
  Phase 1: validate
    ↓ hook:before_validate
    ↓ Task: check_inventory
    ↓ hook:after_check_inventory
  ↓
  Phase 2: execute  
    ↓ hook:before_execute
    ↓ Task: charge_card
    ↓ hook:after_charge_card
    ↓ Task: create_shipment
  ↓
  Phase 3: commit
    ↓ hook:before_commit
    ↓ hook:after_commit
```

---

## Part 1: HRHE Architecture Overview

### 1.1 High-Level Components

```yaml
hrhe_components:
  
  graph_compiler:
    location: "me/hrhe/core/compiler.rs"
    input: "CAEM execution map"
    output: "Compiled execution plan with hook nodes"
    
  scheduler:
    location: "me/hrhe/core/scheduler.rs"
    input: "Execution plan"
    output: "Scheduled work→phases→tasks with hooks"
    
  hook_executor:
    location: "me/hrhe/core/executor.rs"
    input: "Hook chain + work context"
    output: "Executed hooks + modified work state"
    
  wasm_runtime:
    location: "me/hrhe/runtime/wasm_sandbox.rs"
    input: "Hook WASM module + capability bounds"
    output: "Isolated execution result"
    
  work_orchestrator:
    location: "me/hrhe/core/orchestrator.rs"
    input: "Work definition + hook bindings"
    output: "Orchestrated execution flow"
```

---

## Part 2: Graph Compiler

### 2.1 CAEM → Execution Plan

**Input: CAEM**:
```yaml
caem:
  ape: "order.processing.pipeline"
  
  work:
    id: "process_order"
    phases:
      - validate
      - execute
      - commit
      
  tasks:
    - id: "check_inventory"
      phase: "validate"
      
    - id: "charge_card"
      phase: "execute"
      
  hook_bindings:
    - hookpoint: "order.validate.before"
      hooks: ["fraud_detection", "address_validation"]
      
    - hookpoint: "order.execute.before_charge"
      hooks: ["loyalty_points_check", "promo_code_apply"]
```

**Compilation Process**:
```rust
// me/hrhe/core/compiler.rs
pub struct GraphCompiler;

impl GraphCompiler {
    pub fn compile(&self, caem: &CAEM) -> ExecutionPlan {
        // Step 1: Build work graph
        let work_graph = self.build_work_graph(&caem.work);
        
        // Step 2: Inject hook nodes
        let hooked_graph = self.inject_hooks(
            work_graph, 
            &caem.hook_bindings
        );
        
        // Step 3: Validate dependencies
        self.validate_dependencies(&hooked_graph)?;
        
        // Step 4: Optimize execution order
        let optimized = self.optimize_execution_order(hooked_graph);
        
        // Step 5: Generate execution plan
        ExecutionPlan {
            work_id: caem.work.id,
            graph: optimized,
            entry_point: self.find_entry_point(&optimized),
        }
    }
    
    fn inject_hooks(
        &self, 
        work_graph: WorkGraph,
        bindings: &[HookBinding],
    ) -> HookedGraph {
        let mut graph = work_graph;
        
        for binding in bindings {
            // Find target task/phase
            let target = graph.find_node(&binding.hookpoint);
            
            // Insert hook nodes
            for hook in &binding.hooks {
                let hook_node = HookNode {
                    id: hook.id,
                    stage: hook.stage, // before/after/around
                    priority: hook.priority,
                };
                
                graph.insert_hook_node(target, hook_node);
            }
        }
        
        graph
    }
}
```

**Output: Execution Plan**:
```yaml
execution_plan:
  work_id: "process_order"
  
  nodes:
    - id: "hook.fraud_detection"
      type: "hook"
      stage: "before"
      target: "task.check_inventory"
      priority: 100
      
    - id: "task.check_inventory"
      type: "task"
      phase: "validate"
      
    - id: "hook.loyalty_check"
      type: "hook"
      stage: "before"
      target: "task.charge_card"
      priority: 50
      
    - id: "task.charge_card"
      type: "task"
      phase: "execute"
      
  edges:
    - {from: "hook.fraud_detection", to: "task.check_inventory"}
    - {from: "task.check_inventory", to: "hook.loyalty_check"}
    - {from: "hook.loyalty_check", to: "task.charge_card"}
```

---

## Part 3: Scheduler - Work/Phases/Tasks Orchestration

### 3.1 Scheduler Design

**Purpose**: Schedule work→phases→tasks với hooks

```rust
// me/hrhe/core/scheduler.rs
pub struct WorkScheduler {
    execution_plan: ExecutionPlan,
    resource_pool: ResourcePool,
}

impl WorkScheduler {
    pub async fn schedule_work(&self, work: Work) -> WorkSchedule {
        // Step 1: Decompose work into phases
        let phases = self.decompose_phases(&work);
        
        // Step 2: For each phase, schedule tasks + hooks
        let mut scheduled_phases = vec![];
        
        for phase in phases {
            let tasks = self.schedule_tasks_for_phase(&phase);
            let hooked_tasks = self.inject_hooks_into_tasks(tasks);
            
            scheduled_phases.push(ScheduledPhase {
                phase_id: phase.id,
                tasks: hooked_tasks,
            });
        }
        
        WorkSchedule {
            work_id: work.id,
            phases: scheduled_phases,
        }
    }
    
    fn inject_hooks_into_tasks(
        &self, 
        tasks: Vec<Task>,
    ) -> Vec<ExecutionUnit> {
        let mut units = vec![];
        
        for task in tasks {
            // Find hooks for this task
            let before_hooks = self.find_hooks(&task, Stage::Before);
            let after_hooks = self.find_hooks(&task, Stage::After);
            
            // Build execution sequence
            units.extend(before_hooks.into_iter().map(|h| 
                ExecutionUnit::Hook(h)
            ));
            
            units.push(ExecutionUnit::Task(task));
            
            units.extend(after_hooks.into_iter().map(|h|
                ExecutionUnit::Hook(h)
            ));
        }
        
        units
    }
}
```

**Work Schedule Output**:
```yaml
work_schedule:
  work_id: "process_order_12345"
  
  phases:
    - phase_id: "validate"
      execution_units:
        - {type: "hook", id: "fraud_detection", stage: "before"}
        - {type: "task", id: "check_inventory"}
        - {type: "hook", id: "inventory_metrics", stage: "after"}
        
    - phase_id: "execute"
      execution_units:
        - {type: "hook", id: "loyalty_check", stage: "before"}
        - {type: "task", id: "charge_card"}
        - {type: "hook", id: "payment_notification", stage: "after"}
        - {type: "task", id: "create_shipment"}
```

---

## Part 4: Hook Executor - WASM Runtime Integration

### 4.1 Hook Execution Context

**Critical**: Hooks execute in Actor context, NOT HTTP request context

```rust
// me/hrhe/core/executor.rs
pub struct HookExecutor {
    wasm_runtime: WasmRuntime,
    capability_guard: CapabilityGuard,
}

#[derive(Debug)]
pub struct ActorExecutionContext {
    // NOT HTTP request!
    work: WorkContext,
    phase: PhaseContext,
    task: TaskContext,
    actor: ActorContext,
}

impl ActorExecutionContext {
    // Work context - high-level
    pub struct WorkContext {
        work_id: String,
        work_type: String,  // "process_order", "run_analytics"
        work_payload: serde_json::Value,
        work_metadata: HashMap<String, String>,
    }
    
    // Phase context - execution stage
    pub struct PhaseContext {
        phase_id: String,
        phase_name: String,  // "validate", "execute", "commit"
        phase_state: PhaseState,
    }
    
    // Task context - granular unit
    pub struct TaskContext {
        task_id: String,
        task_name: String,  // "check_inventory", "charge_card"
        task_input: serde_json::Value,
        task_state: TaskState,
    }
    
    // Actor context - who's executing
    pub struct ActorContext {
        actor_type: ActorType,  // User/Agent/Robot/Org
        actor_id: String,
        authority_level: AuthorityLevel,
        capabilities: Vec<String>,
    }
}
```

### 4.2 Hook Execution Flow

```rust
impl HookExecutor {
    pub async fn execute_hook(
        &self,
        hook: &Hook,
        context: &ActorExecutionContext,
    ) -> HookResult {
        // Step 1: Load hook WASM module
        let wasm_module = self.load_wasm_module(&hook.id).await?;
        
        // Step 2: Create capability-bounded sandbox
        let sandbox = self.create_sandbox(
            wasm_module,
            &hook.capabilities,
            &context.actor.capabilities,
        )?;
        
        // Step 3: Inject execution context
        sandbox.set_context(&context)?;
        
        // Step 4: Execute hook
        let result = sandbox.execute_with_timeout(
            hook.timeout_ms
        ).await?;
        
        // Step 5: Validate result schema
        self.validate_result_schema(&result, &hook.output_schema)?;
        
        // Step 6: Apply result (pass/modify/block)
        match result.mode {
            ResultMode::Pass => HookResult::Continue(context.task.task_input),
            ResultMode::Modify => HookResult::Continue(result.modified_input),
            ResultMode::Block => HookResult::Block(result.error),
            ResultMode::Emit => {
                self.emit_event(result.event).await?;
                HookResult::Continue(context.task.task_input)
            }
        }
    }
}
```

---

## Part 5: WASM Runtime - Production Workload Isolation

### 5.1 WASM Sandbox Configuration

```rust
// me/hrhe/runtime/wasm_sandbox.rs
pub struct WasmRuntime {
    engine: wasmtime::Engine,
    linker: wasmtime::Linker<WasmState>,
}

pub struct WasmState {
    // Actor execution state
    work_context: WorkContext,
    phase_context: PhaseContext,
    task_context: TaskContext,
    actor_context: ActorContext,
    
    // Resource limits
    memory_limit_mb: u64,
    cpu_budget_ms: u64,
    
    // Capability bounds
    allowed_capabilities: HashSet<String>,
    
    // Metrics
    memory_used: AtomicU64,
    cpu_used: AtomicU64,
}

impl WasmRuntime {
    pub fn new() -> Self {
        let mut config = wasmtime::Config::new();
        
        // Production-grade settings
        config.wasm_multi_memory(true);
        config.wasm_threads(false);  // No threads in hooks
        config.consume_fuel(true);   // CPU metering
        config.epoch_interruption(true);
        config.max_wasm_stack(512 * 1024);  // 512KB stack
        
        let engine = wasmtime::Engine::new(&config).unwrap();
        let linker = Self::create_linker(&engine);
        
        WasmRuntime { engine, linker }
    }
    
    fn create_linker(engine: &wasmtime::Engine) 
        -> wasmtime::Linker<WasmState> 
    {
        let mut linker = wasmtime::Linker::new(engine);
        
        // Host functions available to hooks
        
        // Read work context
        linker.func_wrap(
            "env", "get_work_payload",
            |mut caller: Caller<'_, WasmState>| -> String {
                let state = caller.data();
                serde_json::to_string(&state.work_context.work_payload)
                    .unwrap()
            }
        ).unwrap();
        
        // Read task input
        linker.func_wrap(
            "env", "get_task_input",
            |mut caller: Caller<'_, WasmState>| -> String {
                let state = caller.data();
                serde_json::to_string(&state.task_context.task_input)
                    .unwrap()
            }
        ).unwrap();
        
        // Emit metric (if capability allowed)
        linker.func_wrap(
            "env", "emit_metric",
            |mut caller: Caller<'_, WasmState>, 
             metric_name: String, 
             value: f64| -> Result<(), String> {
                let state = caller.data();
                
                if !state.allowed_capabilities.contains("infra.metric") {
                    return Err("Capability 'infra.metric' required".into());
                }
                
                // Emit metric to infra
                // ... (implementation)
                Ok(())
            }
        ).unwrap();
        
        linker
    }
}
```

---

## Part 6: Work Orchestrator - Complete Flow

### 6.1 End-to-End Execution

```rust
// me/hrhe/core/orchestrator.rs
pub struct WorkOrchestrator {
    compiler: GraphCompiler,
    scheduler: WorkScheduler,
    executor: HookExecutor,
}

impl WorkOrchestrator {
    pub async fn execute_work(&self, work: Work) -> WorkResult {
        // Step 1: Compile CAEM to execution plan
        let execution_plan = self.compiler.compile(&work.caem)?;
        
        // Step 2: Schedule work→phases→tasks
        let schedule = self.scheduler.schedule_work(work).await?;
        
        // Step 3: Execute each phase
        let mut phase_results = vec![];
        
        for phase in schedule.phases {
            let result = self.execute_phase(phase).await?;
            phase_results.push(result);
        }
        
        WorkResult {
            work_id: work.id,
            phases: phase_results,
            status: WorkStatus::Completed,
        }
    }
    
    async fn execute_phase(&self, phase: ScheduledPhase) 
        -> PhaseResult 
    {
        let mut task_results = vec![];
        
        // Execute sequence: hooks → tasks → hooks
        for unit in phase.execution_units {
            match unit {
                ExecutionUnit::Hook(hook) => {
                    let result = self.executor.execute_hook(
                        &hook,
                        &self.build_actor_context(&phase),
                    ).await?;
                    
                    // Handle hook result
                    match result {
                        HookResult::Block(err) => {
                            return PhaseResult::Failed(err);
                        }
                        HookResult::Continue(modified_input) => {
                            // Update task input with modified data
                            self.update_task_input(modified_input);
                        }
                    }
                }
                
                ExecutionUnit::Task(task) => {
                    let result = self.execute_task(task).await?;
                    task_results.push(result);
                }
            }
        }
        
        PhaseResult::Success(task_results)
    }
}
```

---

## Part 7: Production Example - Order Processing

### 7.1 Complete Flow

**Work Definition**:
```yaml
work:
  id: "process_order_12345"
  type: "ecommerce.order.process"
  
  payload:
    order_id: "ORD-12345"
    user_id: "user_abc"
    items: [{sku: "PROD-001", qty: 2}]
    payment: {method: "card", token: "tok_xyz"}
    
  phases:
    - validate
    - execute
    - commit
```

**Hook Bindings**:
```yaml
hooks:
  - hookpoint: "order.validate.before"
    hooks:
      - id: "fraud_detection"
        priority: 100
        capabilities: ["data.read", "infra.alert"]
        
  - hookpoint: "order.execute.before_charge"
    hooks:
      - id: "loyalty_points"
        priority: 50
        capabilities: ["data.read", "data.write"]
```

**Execution Trace**:
```
[WORK] process_order_12345 START
  
  [PHASE] validate START
    [HOOK] fraud_detection@before (100ms)
      → Check fraud score
      → Result: PASS (score: 0.1)
    
    [TASK] check_inventory (50ms)
      → SKU PROD-001: 50 in stock
      → Result: OK
      
  [PHASE] validate COMPLETE
  
  [PHASE] execute START
    [HOOK] loyalty_points@before (30ms)
      → User has 500 points
      → Apply 50 point discount
      → Modified payment: $95 → $90
      
    [TASK] charge_card (200ms)
      → Charge $90 to card tok_xyz
      → Result: SUCCESS (charge_id: ch_abc)
      
    [TASK] create_shipment (100ms)
      → Create shipment SHIP-789
      → Result: OK
      
  [PHASE] execute COMPLETE
  
  [PHASE] commit START
    [TASK] update_inventory (20ms)
    [TASK] send_confirmation_email (50ms)
  [PHASE] commit COMPLETE
  
[WORK] process_order_12345 COMPLETE (450ms total)
```

---

*HRHE Architecture Complete - Part 1/3*

*Next: Graph Compiler Details & Scheduler Algorithm*

*CSA - 2026-03-09*
