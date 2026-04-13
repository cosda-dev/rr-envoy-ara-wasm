# Hookpoint System Canon - Complete Reference

```yaml
header:
  id: AIL://hace.infra.hookpoint-system.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  analogy: "Drupal hooks for Alliance engines"
  authority_model: "BigTech defines hookpoints, Vendors implement hooks"
  source: "/mnt/user-data/outputs/HOOKPOINT-SYSTEM-CANON.md"
  size: "~80KB, ~1,400 lines"
```

---

## Document Location

**Full specification**: `/mnt/user-data/outputs/HOOKPOINT-SYSTEM-CANON.md`

**Contents**: 12 major parts covering complete hookpoint system

---

## Quick Reference Summary

### Part 1: Authority Model

```yaml
three_tiers:
  tier_1_bigtech_t4:
    can: "Define hookpoints in core/mod/*"
    cannot: "Cannot remove hookpoints"
    
  tier_2_vendor_t2:
    can: "Implement hooks in x/hok/*"
    cannot: "Cannot create hookpoints"
    
  tier_3_aia_cogen:
    can: "Generate & assemble hooks"
    cannot: "Cannot bypass contracts"
```

### Part 2: Hookpoint Definition (BigTech)

**Naming**: `<engine>.<module>.<lifecycle>_<action>`

**Examples**:
- `royda.scheduler.before_enqueue`
- `hace.auth.after_verify_token`
- `rosa.kernel.on_context_switch`

**Declaration Location**: `core/routes/hookpoints.rs`

### Part 3: Hook Implementation (Vendor)

**Location**: `x/hok/{vendor}_hooks.rs`

**Example**:
```rust
#[hook("royda.scheduler.before_enqueue")]
pub async fn premium_priority_boost(mut task: TaskRequest) -> Result<TaskRequest> {
    if is_premium_user(&task.actor).await? {
        task.priority = task.priority.saturating_add(50);
    }
    Ok(task)
}
```

### Part 4: Lifecycle Phases

```yaml
lifecycles:
  before: "Can modify input, can cancel"
  after: "Cannot modify, observe only"
  on_error: "Error handling & recovery"
  around: "Wrap entire action"
```

### Part 5: Hook Priority

```yaml
priority_range: "0-1000"

defaults:
  critical: "900-1000"
  high: "700-899"
  normal: "400-699"
  low: "100-399"
  monitoring: "0-99"
```

### Part 6-10: Concrete Hookpoint Catalog

**Core Hookpoints**:
- `royda.core.before_init`
- `royda.core.after_init`
- `royda.core.before_shutdown`

**IO/IPO Hookpoints**:
- `royda.io.before_input_validate`
- `royda.io.before_process`
- `royda.io.after_process`
- `royda.io.before_output_send`

**IO/PEG Hookpoints**:
- `royda.io.on_port_open`
- `royda.io.before_execute`
- `royda.io.before_gate_check`

**IO/RAC Protocol Hookpoints**:
- `royda.io.rac.before_a2a_call`
- `royda.io.rac.before_api_request`
- `royda.io.rac.before_ws_send`
- `royda.io.rac.on_rpc_call`

**Scheduler Hookpoints** (Most Important):
- `royda.scheduler.before_enqueue`
- `royda.scheduler.after_enqueue`
- `royda.scheduler.before_execute`
- `royda.scheduler.after_execute`
- `royda.scheduler.on_task_complete`
- `royda.scheduler.on_task_error`
- `royda.scheduler.on_timeout`

**Mod Hookpoints (Examples)**:
- `royda.mod.stripe.before_charge`
- `royda.mod.stripe.after_charge`
- `royda.mod.openai.before_complete`
- `royda.mod.openai.after_complete`

### Part 11: Real Code Examples

**4 Production Examples**:
1. Premium user priority boost
2. Fraud detection on payment
3. Auto-retry on transient errors
4. Context injection

### Part 12: Hook Discovery

**CLI Tool**: `hace hookpoint list/info`

**Auto-generated docs**: `hookpoints.yaml`

---

## Integration with FES

```yaml
fes_structure:
  core:
    routes/:
      hookpoints.rs: "Hookpoint definitions (T4+ only)"
      hookpoints.yaml: "Hookpoint metadata"
      
  x/:
    hok/:
      vendor_hooks.rs: "Vendor implementations"
      
  manifest.ail:
    hookpoint_section:
      exposes: "Hookpoints this engine exposes"
      implements: "Hooks this APE implements"
```

---

## Key Insights

```yaml
architecture:
  rfn_afn: "Feature addresses (what)"
  fan: "Feature network (how connected)"
  hookpoints: "Extension points (where to plug)"
  hook_abi: "Extension interface (how to plug)"
  fhp: "Hook protocol (binding mechanism)"
  
ecosystem_impact:
  vendors: "Can extend BigTech engines without forking"
  bigtech: "Controlled extension points with governance"
  aia_cogen: "Auto-generate hooks via vibe/assemble"
```

---

## See Also

- `fan-feature-address-network.md` - Feature graph topology
- `rfn-afn-routing-canon.md` - Execution addressing
- `hook-abi-specification.md` - Binary interface (TO BE CREATED)
- `fhp-hook-protocol.md` - Discovery protocol (TO BE CREATED)
- `fmp-marketplace-protocol.md` - Distribution (TO BE CREATED)

---

*For complete specification with all 12 parts and concrete examples, see:*
**/mnt/user-data/outputs/HOOKPOINT-SYSTEM-CANON.md**

*CSA - 2026-03-09*
