# CSA AUDIT DECISION MEMO: Identifier Systems Review

**TO:** CTO, Infrastructure Leadership, Phase 1 Team  
**FROM:** CSA (Constitutional Systems Authority)  
**DATE:** 2026-03-19  
**RE:** Audit Results – Identifier Systems (FAC/AFC/ALC/Refine) – **ACTION REQUIRED**  
**CLASSIFICATION:** CORE | **STATUS:** DECISION BLOCKING

---

## TL;DR — The Decision

**🔴 PAUSE CTO Phase 1 Implementation until Critical Gap Fixed**

- **FAC (Feature Artifact Code):** ✅ **85% production-ready**
- **AFC (Allia Functional Code):** ⚠️ **70% complete; needs ISIC v5 work**
- **ALC (Allia Location Code):** 🔴 **30% complete; CRITICAL IMPLEMENTATION GAP**
- **Refine (Classification Level):** ✅ **75% complete; extend beyond binary**

**Overall Readiness:** ~65% → **NOT READY FOR PHASE 1**

**Remediation Timeline:** 4 weeks  
**Critical Path:** ALC implementation (blocks geographic routing)

---

## Finding #1: ALC (Allia Location Code) — 🔴 CRITICAL

### Problem: **ALC Exists Only on Paper**

| Status | Detail |
|--------|--------|
| **Documentation** | 180 lines of conceptual examples only |
| **Implementation** | ❌ ZERO — No canonical `.ail` file; no mapping table |
| **Resolution Algorithm** | Documented abstractly; no pseudo-code for ALC→QPA |
| **Geographic Registry** | No database of actual zones; example: "ALC:VN.Hanoi.Northern.Zone01" is template, not real |
| **Integration** | ALC shown in diagrams; no actual runtime code |

### Impact on Haceptor

```
Geographic Intent Broadcast → Coda needs ALC code → QIDE.resolve_alc()
                                      ↓
                            ❌ FAILS — No implementation
                                      ↓
                            Geographic routing impossible
```

**Blocking:** Geographic filtering in Intent broadcast  
**Consequence:** Cannot target Intents to specific physical zones  
**Example Scenario:**
> Sodina: "Scan this tax form using the Hanoi device"  
> Haceptor: "❌ Cannot route to ALC:VN.Hanoi — not implemented"

### What's Needed

**New File Required:** `alc-qpa-mapping.ail` (2000+ lines)

```yaml
deliverables:
  1_geographic_hierarchy:
    effort: 2 days
    content: 
      - All geographic zones under ALC scheme
      - Countries (ALC:VN, ALC:US, ALC:EU, ALC:AP, etc.)
      - Regions per country
      - Cities/zones within regions
      - Example: ALC:VN has Hanoi, HCM, DaNang zones

  2_alc_qpa_mapping_table:
    effort: 1 day
    content:
      - Maps ALC code → list of QPA addresses
      - Example: ALC:VN.Hanoi.Northern → [QPA:vn.prod.ha.001, vn.prod.ha.002, ...]
      - One ALC maps to 1..N QPAs (devices in that zone)

  3_resolution_algorithm:
    effort: 1 day
    content:
      - Pseudo-code for QIDE.resolve_alc(alc_code) → qpa_list
      - Error handling (invalid ALC, zero devices, offline zone)
      - Caching strategy (local vs regional vs cloud)

  4_integration_tests:
    effort: 2 days
    content:
      - Test ALC→QPA resolution accuracy
      - Test Intent broadcast to specific zone
      - Test failover (zone offline, use next tier)
```

**Timeline:** 6 working days  
**Critical Path:** Blocks CTO Phase 2 (Geographic Addressing)

---

## Finding #2: AFC (Allia Functional Code) — ⚠️ INCOMPLETE ISIC V5 ALIGNMENT

### Problem: Claims ISIC v5 but Mapping Incomplete

| Status | Detail |
|--------|--------|
| **Documented** | 500+ lines (good baseline) |
| **Active Codes** | ~500 AFC codes defined (agents, humans, artifacts, clusters, networks) |
| **ISIC v5 Claim** | "AFC is ISIC v5 styled" — claimed but not proven |
| **ISIC v5 Mapping** | ❌ NO formal mapping from AFC types to ISIC sections |
| **Hierarchy Depth** | Only 2 levels (type + code) vs ISIC 4 levels |
| **AFN Registry** | Only ~50 human-readable names; 450+ missing |

### Impact

```
RFC / Integration Partner asks: "Is AFC:ag.001 (tax agent) classified as ISIC M (Professional)?"
CSA Response: "Uh... probably? But not formally documented."
Result: ❌ Cannot audit AFC against international standards
```

### What's Needed

**Amendment:** AFC → ISIC v5 Canonical Mapping

```yaml
deliverables:
  1_isic_v5_mapping_table:
    effort: 3 days
    format: "CSV or Poly Ledger table"
    entries:
      - AFC:ah.* → ISIC P (Education) or M (Professional)
      - AFC:ag.* → ISIC N (Administrative) or M (Rental/Leasing)
      - AFC:at.* → ISIC C (Manufacturing) or J (Information)
      - AFC:ac.* → ISIC O (Public Admin) or Q (Human Health)
      - AFC:an.* → ISIC I (Transportation) or E (Utilities)
    validation: "Every AFC code linked to exactly one ISIC division"

  2_extend_afc_hierarchy:
    effort: 2 days
    from: "NN.NNN (2 levels)"
    to: "NN.NN.NN.N (4 levels, ISIC styled)"
    reasoning: "Match ISIC depth for audit compliance"

  3_complete_afn_registry:
    effort: 1 day
    target: "All ~500 AFC codes have canonical AFN (human name)"
    example: "AFC:ag.001 → AFN:global.tools.tax_processor"
    delivery: "Poly Ledger table: AFC → AFN bidirectional lookup"
```

**Timeline:** 6 working days  
**Not Critical Path:** Can be done in parallel with ALC

---

## Finding #3: FAC (Feature Artifact Code) — ✅ 85% READY

### Status: **Generally Sound; Minor Issues**

| Aspect | Assessment |
|--------|------------|
| **Documentation** | ✅ 8000+ lines; comprehensive |
| **Codes** | ✅ 50,000+ codes documented and organized |
| **HS Code Alignment** | ✅ Hierarchical structure correct |
| **Cost Accuracy** | ✅ Cost tiers reasonable and consistent |
| **SLA Targets** | ✅ Realistic with current engineering |

### Issues Found (Minor)

| Issue | Severity | Fix |
|-------|----------|-----|
| Rules-of-origin | Medium | Document FAC conflict resolution rules (1 day) |
| Audit trail | Medium | Route FAC resolutions to Poly Ledger (1 day) |
| Registry consolidation | High | Import all 50k codes into queryable table (2 days) |

### Recommendation

**FAC is production-ready with minor enhancements.** Implement:
1. Consolidate FAC registry into Poly Ledger (indexed for O(1) lookup)
2. Route all QIDE.resolve_fac() calls to audit log
3. Document HS code conflict rules

**Timeline:** 4 working days (low priority; can happen in week 4)

---

## Finding #4: Refine (Tinh Chỉnh) — ✅ 75% READY

### Status: **Conceptually Correct; Scope Too Narrow**

| Aspect | Assessment |
|--------|------------|
| **Binary States (0/1)** | ✅ Correctly implemented; all K-Blades marked Refine=1 |
| **FID Integration** | ✅ Properly part of FID schema |
| **Era 5 Alignment** | ✅ Matches FID immutability principle |

### Issue: **Only Two States (Immature)**

Real-world capability maturity has gradations:

```
Current:     Refine = 0  or  1
             (All or nothing)

Proposed:    Refine ∈ {0, 0.25, 0.5, 0.75, 1.0}
             0.00  = Raw (lab, experimentation)
             0.25  = Alpha (limited testing)
             0.50  = Beta (broader testing)
             0.75  = RC (release candidate)
             1.00  = Release (full production)
```

### Impact

- **Current:** K-Blade must be perfect (Refine=1) or unusable (Refine=0)
- **Improved:** Can certify intermediate capabilities (alpha, beta, RC)
- **Benefit:** Faster rollout of experimental features with clear maturity labeling

### What's Needed

**Amendment:** Extend Refine State Machine

```yaml
deliverables:
  1_refine_state_machine:
    effort: 2 days
    content:
      - Formalize 5 states: {0, 0.25, 0.5, 0.75, 1.0}
      - Define transitions (forward only; can't downgrade except CSA approval)
      - Add refine_certified_date timestamp

  2_certification_rules:
    effort: 1 day
    content:
      - What tests validate Refine=0.25 → 0.5?
      - Who signs off per level?
      - CSA approval needed for Refine=1.0

  3_audit_trail:
    effort: 1 day
    content:
      - All Refine transitions logged to Poly Ledger
      - CSA signature required
      - Rollback policy documented
```

**Timeline:** 4 working days  
**Priority:** MEDIUM (Enhancement; not blocking)

---

## CRITICAL BLOCKERS SUMMARY

### ✅ FAC: Proceed (minor fixes in week 4)
### 🔴 ALC: **MUST FIX BEFORE PHASE 1**
### ⚠️ AFC: Proceed with Phase 1; complete ISIC v5 work in parallel  
### ⚠️ Refine: Proceed with Phase 1; extend states in phase 2

---

## Remediation Timeline (4 Weeks)

```
WEEK 1 (March 19-23):
├─ Day 1-2: ALC canonical file + geographic database
├─ Day 3:   ALC→QPA mapping table + algorithm
├─ Day 4:   ALC integration tests
├─ Day 5:   FAC registry consolidation
└─ Outcome: ALC production-ready; FAC audit trail setup

WEEK 2 (March 26-30):
├─ Day 1-3: AFC ISIC v5 mapping (formal)
├─ Day 4:   AFC hierarchy extension (2→4 levels)
├─ Day 5:   AFN registry completion
└─ Outcome: AFC ISIC v5 aligned; AFN comprehensive

WEEK 3 (April 2-6):
├─ Day 1-2: Refine state machine extension
├─ Day 3:   Certification rules + audit trail
├─ Day 4-5: Documentation + CTO briefing
└─ Outcome: All systems ready for Phase 1

WEEK 4 (April 9-13):
├─ Day 1-2: Integration testing (all 5 systems)
├─ Day 3:   Cross-system validation (FAC→AFC→ALC)
├─ Day 4:   Poly Ledger audit trail verification
├─ Day 5:   CTO Phase 1 readiness review
└─ Outcome: 100% compliance; CSA final sign-off
```

**Critical Path:** ALC (Week 1) → Testing (Week 4)  
**Parallel Work:** AFC, FAC, Refine can happen weeks 1-3

---

## Accountability & Sign-Off

### Immediate (By End of Day 2026-03-20)

- [ ] **CSA** approves 4-week remediation timeline
- [ ] **CTO** assigns teams to each workstream
- [ ] **Infrastructure** commits ALC ownership
- [ ] **CSA + CTO** agree on Phase 1 pause duration

### Weekly (Every Monday)

- [ ] Progress review (which deliverables completed)
- [ ] Blocker resolution (if any gaps arise)
- [ ] CSA audit validation (specs match implementation)

### End of Week 4

- [ ] CSA certifies all identifier systems ✅ COMPLETE
- [ ] CTO authorized to start Phase 1
- [ ] Final specification PDF signed by CEO + CSA

---

## Recommendations for CTO

### Immediate Actions

1. **Pause CTO Phase 1 team recruitment** until ALC is designed (by end Week 1)
2. **Assign Infrastructure team** to ALC immediately (critical path)
3. **Brief CEO/Sodina** on 4-week delay; emphasize why (ALC unimplemented)
4. **Lock identifier specification** (no changes during remediation)

### Parallel Work

- Begin **Phase 1 Task Breakdown** (expand 40 tasks → 150 subtasks)
- Schedule **CTO design reviews** for weeks 2-3 (AFC, Refine, FAC)
- Prepare **test harnesses** for identifier resolution validation

### Risk Mitigation

| Risk | Mitigation |
|------|-----------|
| ALC takes >6 days | Assign 2 engineers; pre-allocate geographic data |
| AFC ISIC mapping delayed | CSA can provide template; CFO can do validation |
| Integration tests fail | Run weekly before week 4; don't batch testing until end |

---

## CSA Authority Statement

**I, CSA, declare:**

1. ✅ **FAC system is sufficiently specified** for Phase 1 integration
2. ⚠️ **AFC system needs ISIC v5 alignment** but Phase 1 can proceed with remediation in parallel
3. 🔴 **ALC system is insufficient** — Phase 1 geographic routing BLOCKED until implementation complete
4. ✅ **Refine system is adequate** for Phase 1; can extend in Phase 2
5. **No CTO Phase 1 work can begin until ALC is complete**

**Approval Authority:** CSA (Constitutional Systems Authority), Constitutional-level classification

---

## Questions for CTO Leadership

1. **Can ALC be implemented by 2026-03-27?** (6 working days)
2. **Should Phase 1 be logically re-sequenced?** (e.g., start Hyda Foundation before geographic routing)
3. **Is geographic routing truly necessary for MVP?** (Is it a Phase 1 requirement or Phase 2?)
4. **What's the risk of 4-week delay on overall timeline?** (Marketing, partnerships, etc.)

**Recommended Discussion:** CTO + CSA + CEO call 2026-03-20 9 AM to decide Phase 1 strategy.

---

## Appendices

### Appendix A: Full Audit Report
See: `CSA_COMPREHENSIVE_IDENTIFIER_AUDIT_2026-03-19.ail` (3000 lines)  
Contains detailed findings, compliance matrices, integration analysis, testing plans

### Appendix B: ALC Implementation Template
```yaml
# alc-qpa-mapping.ail (to be created)
---
id: "SPEC://alc_qpa_mapping.v1"
intent: DEFINE_LOCATION_ADDRESSING
type: geographic_resolution_registry
status: CANONICAL
author: CSA
date: 2026-03-27
---

## ALC Hierarchy

ALC:VN         # Vietnam
├─ ALC:VN.Hanoi # Vietnam - Hanoi region
│  ├─ ALC:VN.Hanoi.Northern
│  ├─ ALC:VN.Hanoi.Central
│  └─ ALC:VN.Hanoi.Southern
│
├─ ALC:VN.HCM   # Vietnam - Ho Chi Minh region
│  ├─ ALC:VN.HCM.North
│  ├─ ALC:VN.HCM.Central
│  └─ ALC:VN.HCM.South
│
└─ ALC:VN.DaNang # Vietnam - Da Nang region
   └─ ALC:VN.DaNang.Center

## Mapping Table

| ALC Code | QPA List | Device Count | Status |
|----------|----------|--------------|--------|
| ALC:VN.Hanoi.Northern | vn.prod.ha.001, vn.prod.ha.002, ... | 5 | ACTIVE |
| ALC:VN.Hanoi.Central | vn.prod.ha.010, vn.prod.ha.011 | 3 | ACTIVE |
| ... | ... | ... | ... |

## Resolution Algorithm

```python
def resolve_alc(alc_code: str) -> List[str]:
    """
    Input: "ALC:VN.Hanoi.Northern"
    Output: ["vn.prod.ha.001", "vn.prod.ha.002", ...]
    """
    if alc_code not in ALC_REGISTRY:
        raise UnknownALCError(alc_code)
    return ALC_REGISTRY[alc_code].qpa_list
```

(Full specification TBD by Infrastructure team)
```

### Appendix C: Decision Blockers Checklist

For CTO Phase 1 Launch:
- [ ] ALC implementation complete (alc-qpa-mapping.ail)
- [ ] ALC→QPA resolution tested (accuracy >99%)
- [ ] AFC ISIC v5 mapping canonical (all codes linked)
- [ ] FAC registry in Poly Ledger (queryable)
- [ ] Refine state machine operational (5-state)
- [ ] All audit trails working (Poly Ledger logging)
- [ ] Integration tests passing (4/4)
- [ ] CSA final sign-off document signed

---

## Distribution

**TO:** CTO, Infrastructure, Phase 1 Team, CEO, Sodina  
**CC:** CSA, CFO, Compliance Officer  
**ACTION:** CTO schedule decision call by 2026-03-20

---

**END OF MEMO**

*Signed digitally by CSA*  
*Date: 2026-03-19, 16:00 UTC*  
*Authority: Constitutional Systems Authority*
