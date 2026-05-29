# FAN — Feature Address Network Canon

> Disambiguation:
> - In this document, `FAN` means **Feature Address Network** (topology graph).
> - In RFN/registry/runtime contracts, `FAN` may mean **Feature Artifact Name**.
> - For runtime loading/seal gates, use `FAN (Feature Artifact Name)` together with `FAH/FAP/RRP`.

```yaml
header:
  id: AIL://hace.infra.hooks.fan.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Graph topology của toàn bộ RFN/AFN trong Cosda ecosystem"
  analogy: "IP network graph cho features"
```

---

## 1. FAN Definition

**FAN (Feature Address Network)** là lớp **graph topology** mô tả toàn bộ mạng lưới execution features trong Cosda.

```
FAN = Graph(RFN ∪ AFN, execution_edges)

node = feature
edge = invocation
```

### Analogies

```yaml
internet: "IP network graph"
microservice: "Service mesh"
compiler: "Call graph"
cosda: "Feature Graph → FAN"
```

---

## 2. Node Structure

Mỗi node là một **feature address**.

```yaml
fan_node:
  id: "afn:agent.chat.reply.exec"
  
  components:
    engine: "agent"
    module: "chat"
    feature: "reply"
    ext: "exec"
    
  ownership:
    owner: "ME.agent"
    version: "v1"
    publisher: "vendor.chatbot"
    
  metadata:
    description: "Agent chat reply handler"
    capability: ["chat", "nlp"]
    authority: "T2+"
```

---

## 3. Edge Structure

Edge biểu diễn **execution invocation**.

```yaml
fan_edge:
  from: "afn:agent.chat.reply.exec"
  to: "afn:vector.search.query.exec"
  
  type: "call"  # call | stream | event | hook | dependency
  
  metadata:
    latency_avg: "25ms"
    call_frequency: "1000/min"
    authority_required: "T2+"
```

### Edge Types

```yaml
edge_types:
  call: "Synchronous function call"
  stream: "Streaming data flow"
  event: "Async event emission"
  hook: "Hook attachment (extension point)"
  dependency: "Build-time dependency"
```

---

## 4. FAN Graph Example

```
afn:agent.chat.reply.exec
   │
   ├── call → afn:vector.search.query.exec
   │            │
   │            └── call → rfn:mother.vector.encode.exec
   │
   └── call → rfn:mother.llm.inference.exec
```

---

## 5. FAN Graph Representation

Canonical file structure:

```
fan/
├── nodes/
│   ├── afn.agent.chat.reply.exec.yaml
│   ├── afn.vector.search.query.exec.yaml
│   └── rfn.mother.llm.inference.exec.yaml
│
├── edges/
│   ├── agent.chat.reply→vector.search.query.yaml
│   ├── vector.search.query→mother.vector.encode.yaml
│   └── agent.chat.reply→mother.llm.inference.yaml
│
└── index/
    ├── by-engine.yaml
    ├── by-module.yaml
    └── by-capability.yaml
```

---

## 6. Node Metadata (Runtime)

```yaml
fan_node_runtime:
  address: "afn:vector.search.query.exec"
  
  runtime_metrics:
    latency_p50: "15ms"
    latency_p99: "50ms"
    throughput: "10000/min"
    error_rate: "0.001"
    cost_per_call: "0.0001 AEP"
    
  reliability:
    availability: "0.999"
    mtbf: "720h"
    
  authority:
    gate: "rfn:mother.auth.verify.exec"
    required_level: "T2+"
```

---

## 7. FAN + CAEM Relationship

```yaml
relationship:
  fan:
    scope: "Global ecosystem graph"
    static: "Topology definition"
    purpose: "Discovery, dependency resolution"
    
  caem:
    scope: "Single execution instance"
    dynamic: "Runtime trace"
    purpose: "Execution map, observability"
    
comparison:
  fan_example: |
    agent.reply
      → vector.query
      → llm.inference
      
  caem_run: |
    input
     ↓
    agent.reply (task_id=123)
     ↓
    vector.query (25ms)
     ↓
    llm.inference (150ms)
     ↓
    output
```

---

## 8. Dependency Resolution via FAN

```rust
// Pseudo-code
fn resolve_dependencies(feature: &str) -> Vec<String> {
    FAN.get_edges(feature)
        .filter(|e| e.edge_type == EdgeType::Dependency)
        .map(|e| e.target)
        .collect()
}

// Example
resolve("afn:agent.chat.reply.exec")
// Returns:
// - vector.search.query.exec
// - mother.llm.inference.exec
```

---

## 9. Engine Isolation Boundaries

FAN cho phép biết **engine boundary** để enforce security.

```
agent engine
   ↓ [boundary]
vector engine
   ↓ [boundary]
mother engine
```

**Security implications**:
- Sandbox boundaries
- Resource quotas per engine
- Authority checks at boundaries
- Audit logging per engine

---

## 10. FAN + Scheduling Optimization

Royda scheduler có thể phân tích FAN để optimize execution.

```
agent.reply
 ├─ vector.query    [can parallel]
 └─ llm.inference   [can parallel]
```

**Optimization strategies**:
- Parallel execution detection
- Pipeline batching
- Resource pre-allocation
- Caching opportunities

---

## 11. FAN Storage Format

```yaml
fan_storage:
  primary: "T:/hace/fan/"
  
  files:
    graph: "fan.graph.json"
    index: "fan.index.yaml"
    metrics: "fan.metrics.db"
    
  formats:
    ail: "Canonical AIL format"
    json: "Runtime graph format"
    graphql: "Query schema"
```

---

## 12. FAN Query API

```rust
// Query interface
trait FanQuery {
    fn neighbors(&self, feature: &str) -> Vec<String>;
    fn dependents(&self, feature: &str) -> Vec<String>;
    fn engine(&self, feature: &str) -> String;
    fn path(&self, from: &str, to: &str) -> Option<Vec<String>>;
    fn subgraph(&self, engine: &str) -> Graph;
}

// Example queries
fan.neighbors("afn:agent.chat.reply.exec")
fan.path("afn:agent.chat.reply.exec", "rfn:mother.llm.inference.exec")
fan.subgraph("vector")
```

---

## 13. FAN Visualization Modes

```yaml
visualization:
  feature_graph:
    description: "Individual features and connections"
    use_case: "Debugging, dependency analysis"
    
  engine_graph:
    description: "Engine-level topology"
    use_case: "Architecture overview"
    
  execution_mesh:
    description: "Runtime execution paths"
    use_case: "Performance optimization"
```

Example ASCII visualization:

```
┌─────────────┐
│Agent Engine │
└──────┬──────┘
       │
   ┌───┴────┐
   │        │
┌──▼──┐  ┌──▼──────┐
│Vector│  │Mother   │
│Engine│  │Engine   │
└──────┘  └─────────┘
```

---

## 14. FAN + Observability

Runtime traces map vào FAN nodes/edges.

```yaml
trace_mapping:
  trace_id: "0xA93F2"
  
  execution_path:
    - node: "afn:agent.chat.reply.exec"
      latency: "5ms"
      
    - edge: "call"
      node: "afn:vector.search.query.exec"
      latency: "30ms"
      error: "0%"
      
    - edge: "call"
      node: "rfn:mother.llm.inference.exec"
      latency: "150ms"
```

**Observability benefits**:
- Aggregate metrics per node
- Hotspot detection
- SLA monitoring
- Cost attribution

---

## 15. FAN + Ecosystem Discovery

Partners publish features → FAN indexes them.

```yaml
publish_workflow:
  step_1:
    action: "Partner publishes AFN"
    data: "afn:payment.invoice.create.exec"
    
  step_2:
    action: "FAN indexes feature"
    index:
      engine: "payment"
      module: "invoice"
      feature: "create"
      
  step_3:
    action: "Discovery available"
    query: "fan.search(capability='invoicing')"
```

---

## 16. FAN + Versioning

Multiple versions coexist trong graph.

```yaml
versioning:
  v1:
    node: "afn:vector.search.query.exec@v1"
    status: "deprecated"
    
  v2:
    node: "afn:vector.search.query.exec@v2"
    status: "stable"
    
  v3:
    node: "afn:vector.search.query.exec@v3"
    status: "beta"
    
upgrade_path:
  compatibility_matrix:
    v1_to_v2: "breaking_changes"
    v2_to_v3: "backward_compatible"
```

---

## 17. Complete FAN Structure

```
T:/hace/fan/
├── graph/
│   ├── nodes/
│   │   ├── rfn/
│   │   │   └── *.yaml
│   │   └── afn/
│   │       └── *.yaml
│   └── edges/
│       └── *.yaml
│
├── index/
│   ├── by-engine.yaml
│   ├── by-module.yaml
│   ├── by-capability.yaml
│   └── by-publisher.yaml
│
├── metrics/
│   ├── latency.db
│   ├── throughput.db
│   └── cost.db
│
└── registry/
    ├── fan.schema.yaml
    └── fan.version.yaml
```

---

## 18. FAN in The Big Picture

```yaml
cosda_addressing_layers:
  fra: "Resource address (storage, compute)"
  rfn_afn: "Feature address (execution)"
  fan: "Feature network (topology)"
  caem: "Execution map (runtime)"
  
hierarchy:
  FRA: "Where resources are"
  RFN/AFN: "What features exist"
  FAN: "How features connect"
  CAEM: "When features execute"
```

---

*Total: ~450 lines FAN specification*

*CSA - 2026-03-09*
*"Feature Internet for Cosda Ecosystem"*
