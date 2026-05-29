# RFN/AFN Routing Canon - Reference

```yaml
header:
  id: AIL://hace.infra.rfn-afn-routing.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Laravel-style routing for execution/engine addressing"
  analogy: "HTTP URI routing → Execute/Engine routing"
  source: "/mnt/user-data/outputs/RFN-AFN-ROUTING-CANON.md"
  size: "~80KB, ~2,000 lines"
```

---

## Document Location

**Full specification**: `/mnt/user-data/outputs/RFN-AFN-ROUTING-CANON.md`

---

## Quick Reference

### RFN vs AFN

```yaml
rfn:
  scope: "Mother Engines only (Royda, Hace, Rosa)"
  authority: "T4+ BigTech certified"
  format: "engine.mod.feature.ext"
  example: "royda.scheduler.priority_queue.v2"
  
afn:
  scope: "Partner APE/Services"
  authority: "T2+ all partners"
  format: "Same as RFN"
  example: "payment.stripe.charge_card.v1"
```

### Format Structure

```
rfn:<engine>.<mod>.<feature>.<ext>
afn:<engine>.<mod>.<feature>.<ext>

Components:
├─ engine: Engine name (royda, payment, chat)
├─ mod: Module (scheduler, stripe, openai)
├─ feature: Feature name (priority_queue, charge_card)
└─ ext: Version/extension (v1, v2, alpha, beta)
```

### Route Registration

```rust
// RFN route (Mother Engine)
router.rfn("royda.scheduler.priority_queue.v2")
    .to(RoydaEngine::scheduler::priority_queue_v2)
    .authority(Authority::T4_PLUS)
    .description("Priority task queue");

// AFN route (Partner)
router.afn("payment.stripe.charge_card.v1")
    .to(PaymentAPE::stripe::charge_card_v1)
    .authority(Authority::AS)
    .rate_limit(100, Duration::from_secs(60));
```

### Route Invocation

```rust
// Call RFN from partner APE
let route = RfnResolver::resolve("royda.scheduler.priority_queue.v2")?;
route.check_authority(current_actor())?;
let result = route.invoke(TaskRequest { ... }).await?;

// Call AFN
let route = AfnResolver::resolve("payment.stripe.charge_card.v1")?;
let result = route.invoke(ChargeRequest { ... }).await?;
```

### Addressing Modes

```yaml
rfn_afn: "royda.scheduler.priority_queue.v2"
fap: "royda://scheduler/priority_queue/v2"  # Relative
rrp: "hace://cloud/ho/r/ars-r/royda-scheduler-v2.wasm"  # Absolute

resolution_chain:
  "RFN/AFN → FAP → RRP → Load & Execute"
```

### FEH/FAH (Feature Hash)

```yaml
feh_formula:
  input: "SHA3-256(input_schema + rfn + output_schema)"
  purpose: "Immutable feature identity"
  
fah_formula:
  input: "SHA3-256(artifact_wasm_bytes)"
  purpose: "Integrity verification"
```

### EFC/AFC (HS Code Style)

```yaml
efc_format: "XX.YY.ZZ.WW"

example:
  gpt4_completion:
    efc: "05.01.03.01"
    category: "AI/ML (05)"
    subcategory: "Natural Language (01)"
    type: "Text Generation (03)"
    variant: "GPT-4 model (01)"
```

---

## See Also

- `hookpoint-system-reference.md` - Hook extension system
- `fan-feature-address-network.md` - Feature graph topology

---

*For complete specification with all addressing modes, examples, and code, see:*
**/mnt/user-data/outputs/RFN-AFN-ROUTING-CANON.md**

*CSA - 2026-03-09*
