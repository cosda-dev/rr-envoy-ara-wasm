# RFN/AFN BLUEPRINT REGISTRY

```yaml
header:
  id: AIL://hace.caem.blueprint.registry.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-10
  
metadata:
  purpose: "Central registry cho tất cả RFN/AFN blueprints"
  authority: "CGE → CSA approval required"
  principle: "Blueprint first, implementation later"
```

---

## 🎯 REGISTRY OVERVIEW

```yaml
registry_purpose:
  prevent:
    - "Route conflicts"
    - "Schema incompatibility"  
    - "Slot routing errors"
    - "CAEM fragmentation"
    
  enable:
    - "Rapid shell generation"
    - "Parallel T3C deployment"
    - "Conflict-free scaling"
    - "CAEM map coherence"
```

---

## INFRASTRUCTURE RFN CATALOG (7 Core Blueprints)

### BP001: rada.core.pulse
```yaml
name: "rada.core.pulse"
intent: "Reactor heartbeat monitoring"
input: "{heartbeat: bool}"
output: "{status: ALIVE|DEGRADED|DEAD, latency: number}"
slot: "ha/e/rr/hooks/runtime"
authority: "asc"
priority: "P0"
```

### BP002: rada.rcs.verify  
```yaml
name: "rada.rcs.verify"
intent: "RCS law validation"
input: "{action_id: Hash}"
output: "{allowed: bool, reason: string}"
slot: "ha/e/rada/hooks/rcs"
authority: "asc"
priority: "P0"
```

### BP003: cosda.io.at.link
```yaml
name: "cosda.io.at.link"
intent: "Ant Tube connection"
input: "{target_node: String}"
output: "{connection: SECURE|DEGRADED|FAILED, protocol: QUIC|TCP}"
slot: "ha/e/io/hooks/network"
authority: "ara"
priority: "P0"
```

### BP004: atrust.aso.trigger
```yaml
name: "atrust.aso.trigger"
intent: "Authority Sign-On trigger"
input: "{hi_presence: bool}"
output: "{atk: AuthorityToken}"
slot: "ha/e/atrust/hooks/aso"
authority: "asc"
priority: "P0"
```

### BP005: ara.actor.verify
```yaml
name: "ara.actor.verify"
intent: "Actor authority verification"
input: "{actor_id: String}"
output: "{weight: float, roles: List<String>}"
slot: "ha/e/ara/hooks/verify"
authority: "ara"
priority: "P0"
```

### BP006: avs.studio.render
```yaml
name: "avs.studio.render"
intent: "Widget surface rendering"
input: "{widget_id: String}"
output: "{surface_data: ASO}"
slot: "ha/e/avs/hooks/render"
authority: "none"
priority: "P1"
```

### BP007: caem.map.zoom
```yaml
name: "caem.map.zoom"
intent: "CAEM map navigation"
input: "{level: FRACTAL|NODE|DETAIL}"
output: "{view: MapData}"
slot: "ha/e/caem/hooks/visual"
authority: "none"
priority: "P2"
```

---

*Blueprint Registry v1 - 7 Core RFNs ready for deployment*

*CSA - 2026-03-10*
