# CSA CPC System Audit — Quick Reference Summary

**Date:** 2026-03-19 | **Authority:** CSA | **Status:** COMPLETE

---

## System Status At-A-Glance

```
╔════════════════════════════════════════════════════════════════╗
║            CPC (CENTRAL PRODUCT CLASSIFICATION) AUDIT          ║
╠════════════════════════════════════════════════════════════════╣
║                                                                ║
║  What is CPC?                                                 ║
║  UN standard for product/service classification               ║
║  Used in Cosda via QPID (Queryable Position ID)               ║
║  Prefix: cpcu (5-digit hierarchical codes: 00000-99999)       ║
║                                                                ║
║  Current Status: ⚠️ 70% PRODUCTION READY                      ║
║  ├─ Architecture:   ✅ Well-designed                          ║
║  ├─ Specification:  ✅ Complete (QPID fully documented)       ║
║  └─ Operations:     ❌ 5 gaps identified                      ║
║                                                                ║
║  Recommendation: ✅ APPROVED (with conditions)                 ║
║  ├─ Can: Pilot in Vietnam (Q2 2026)                           ║
║  ├─ Can: Use in T3C testing now                               ║
║  └─ Cannot: Global deployment (until gaps fixed)              ║
║                                                                ║
╚════════════════════════════════════════════════════════════════╝
```

---

## 5 Required Improvements (Gaps)

| Priority | Gap | Impact | Effort | Timeline |
|----------|-----|--------|--------|----------|
| **🔴 HIGH** | Device Provisioning | Memory waste on edge devices | 4 weeks | W1-W4 (Mar20-Apr16) |
| **🔴 CRITICAL** | Version Management | Can't upgrade CPC v2.1→v3.0 | 3 weeks | W2-W4 (Apr17-May7) |
| **🔴 HIGH** | Performance Benchmarks | SLA not validated | 2 weeks | W3-W4 (May8-May21) |
| **⚠️ MEDIUM** | Error Handling | Fallbacks undefined | 1.5 weeks | W4-W5 (May22-Jun4) |
| **⚠️ MEDIUM** | Audit Logging | No compliance trail | 2 weeks | W5-W6 (Jun5-Jun18) |

**Total Effort:** 13 weeks | **Team:** 6-8 engineers | **Start:** March 20, 2026

---

## Gap Details (Leadership Summary)

### Gap #1: Device Provisioning Rules (Priority: HIGH)
**Problem:** No policy defining which devices get which CPC subset.
- Vietnam Hyda wastes 50 MB storing US agricultural codes
- No guidance on edge vs. central caching strategy

**Solution:** Create device provisioning matrix with 3 profiles:
- **Local Logistics:** Single country, 512 KB CPC subset
- **Regional Commerce:** Multi-country, 5 MB subset  
- **Global Analytics:** Worldwide, 50 MB full CPC

**Timeline:** 4 weeks | **Blocks:** Phase 2 production

---

### Gap #2: Version Management (Priority: CRITICAL)
**Problem:** When UN releases CPC Rev 3.0, how does Cosda migrate?
- No process for upgrading from v2.1 to v3.0
- Can devices run both versions simultaneously?
- What's deprecation timeline? (v2.1 EOL when?)

**Solution:** Define version lifecycle with 6 states:
- DRAFT (6 months testing)
- RELEASED (UN published; Cosda adopted)
- PREFERRED (default for new queries)
- DEPRECATED (3-year minimum; new queries rejected)
- RETIRED (5-year total service)

**Timeline:** 3 weeks | **Blocks:** Multi-version support (2027 readiness)

---

### Gap #3: Performance Benchmarks (Priority: HIGH)
**Problem:** No documented latency targets or performance SLA.
- Design target "< 5ms" but untested on real hardware
- No per-device monitoring (can't optimize if unmeasured)
- Cold-start latency unknown (first query on booting device)

**Solution:** Complete performance specification:
- **L4 cache hit:** < 0.5ms (LRU in-memory)
- **L3 cache hit:** < 2ms (provisioned subset)
- **L2 deserialize:** < 100ms (first-time bundle unpack)
- **Sustain:** 10k ops/sec per Hyda; 100k ops/sec per Cosda

**Timeline:** 2 weeks | **Blocks:** Phase 2 (must validate SLA)

---

### Gap #4: Error Handling (Priority: MEDIUM)
**Problem:** No spec for what happens when CPC lookup fails.
- Invalid code → what error response?
- Network down → retry? Fall back to cache? Fail?
- Bundle corrupted → re-download or accept cached?

**Solution:** Define 6 error classes with standardized response format:
- CPC_CODE_NOT_FOUND
- CPC_VERSION_NOT_AVAILABLE
- CPC_ACCESS_DENIED (RC policy violation)
- CPC_BUNDLE_UNAVAILABLE (network down)
- CPC_BUNDLE_CORRUPTED (checksum mismatch)
- CPC_LATENCY_BREACH (SLA violation)

**Timeline:** 1.5 weeks | **Blocks:** Stability (can enhance post-Phase 1)

---

### Gap #5: Audit Logging (Priority: MEDIUM/CRITICAL)
**Problem:** Zero audit trail for CPC queries; violates Cosda principle "all actions auditable."
- No way to audit "who accessed export codes" (compliance failure)
- Cannot detect unauthorized access attempts
- Cannot forensics "which devices queried codes on date X"

**Solution:** Log all CPC queries to Poly Ledger:
- **Log:** Actor ID, code, version, authority level, result, cache hit, latency
- **Queryable by:** Actor ID, CPC code, date range, authority level, device ID
- **Retention:** 7 years (Poly Ledger); audit queryable 2 years, aggregate stats 7 years
- **Use cases:** Export control audit, forensics, compliance investigation

**Timeline:** 2 weeks | **Blocks:** Compliance certification (required for Phase 2)

---

## Implementation Roadmap

```
March    April    May      June
│        │        │        │
├─Phase1─┤        │        │  Device provisioning
│        ├─Phase2──┤       │  Version management
│        │        ├─Phase3─┤  Performance benchmarks
│        │        │  ├─Phase4  Error handling
│        │        │  │   ├─Phase5  Audit logging

Critical Path: Phase1 → Phase3 → Phase5 (device → benchmarks → auditing)
Parallel: Phase2 (version management) runs with Phase1
```

**Gantt Timeline:**
- W1-W4 (Mar 20 - Apr 16): Phase 1 (device provisioning)
- W2-W4 (Apr 17 - May 7): Phase 2 (version management)
- W3-W5 (May 8 - May 21): Phase 3 (performance)
- W4-W5 (May 22 - Jun 4): Phase 4 (error handling)
- W5-W6 (Jun 5 - Jun 18): Phase 5 (audit logging)

**Effort:** 13 person-weeks across 8 engineers (CSA + Infrastructure + T3C)

---

## CSA Decision

### ✅ APPROVED (Contingent)

**Can Deploy:**
- ✅ QPID schema registry (CPC v2.1)
- ✅ T3C testing environments (immediate)
- ✅ Pilot production (Vietnam, Q2 2026)

**Cannot Deploy:**
- 🚫 Global production (until Phase 1-3 gates pass)
- 🚫 Multi-version concurrency (until Phase 2)
- 🚫 Export-controlled access (until Phase 5)

### Required Gates Before Full Production

| Gate | Phase | Completion Date | Owner |
|------|-------|-----------------|-------|
| Device provisioning ✅ | Ph1 | 2026-04-16 | CSA + Infra |
| Version lifecycle ✅ | Ph2 | 2026-05-07 | CSA + RFC |
| Performance targets ✅ | Ph3 | 2026-05-21 | T3C + Infra |
| Error handling ✅ | Ph4 | 2026-06-04 | Infra |
| Audit logging ✅ | Ph5 | 2026-06-18 | Infra + CSA |

---

## Resource Allocation

| Team | Phase 1 | Phase 2 | Phase 3 | Phase 4 | Phase 5 | Total |
|------|---------|---------|---------|---------|---------|-------|
| **CSA** | 2w | 1w | - | - | 1.5w | 4.5w |
| **Infrastructure** | 2w | - | 1.5w | 1w | 1.5w | 6w |
| **T3C** | - | 1w | 1.5w | - | - | 2.5w |
| **RFC Coord** | - | 1w | - | - | - | 1w |
| **Contingency** | - | - | - | - | - | 2w |
| **TOTAL** | 4w | 3w | 3w | 1w | 3w | **13w** |

---

## Success Criteria

### Phase 1 (Device Provisioning)
- [ ] CSA approves device matrix
- [ ] Testing: 5+ device types, 3 regions
- [ ] L3 subsets < memory targets

### Phase 2 (Version Management)
- [ ] RFC-2026-05 CSA vote (passed)
- [ ] Poly Ledger amendment signed
- [ ] Parallel version testing (v2.1 & v3.0)

### Phase 3 (Performance)
- [ ] p95 latency < 5ms (> 95% of queries)
- [ ] Throughput: 10k ops/sec per Hyda
- [ ] Cache hitrate > 90% post-warmup

### Phase 4 (Error Handling)
- [ ] All 6 error classes handled
- [ ] Fallback tests pass
- [ ] Code review + CSA approval

### Phase 5 (Audit Logging)
- [ ] 100% query logging working
- [ ] Auditor query interface tested
- [ ] Compliance audit scenario passed

---

## Questions for Leadership

**Q: Why can't we deploy globally now?**  
A: Performance not validated (Phase 3), device optimization incomplete (Phase 1), audit trail missing (Phase 5). Compliance requires all three.

**Q: When can we upgrade to CPC v3.0?**  
A: After Phase 2 (version lifecycle spec completion), predicted Q3 2026. Can't upgrade without defined migration process.

**Q: What's the risk of not fixing these gaps?**  
A: Device memory waste, uncontrolled version proliferation, SLA breaches, no audit trail (compliance violation), unpredictable error behavior.

**Q: Is CPC blocking any Phase 2 work?**  
A: No — Phase 2 CPC is optional feature. Core Haceptor (geographic routing, tax processing) doesn't depend on CPC. But CPC Phase 2 blocks export-controlled product classification.

---

## Next Steps

1. **CSA** approves this audit + implementation roadmap
2. **Infrastructure** starts Phase 1 (Mar 20): device provisioning matrix
3. **T3C** prepares performance test harness (parallel to Ph1)
4. **CSA** schedules weekly gate reviews (Mondays, 10 AM)
5. **All teams** escalate blockers immediately (no waiting for Friday status meetings)

---

## Document References

**Full Audit:** `CSA_AUDIT_CPC_SYSTEM_IMPROVEMENT_PROPOSAL_2026-03-19.ail` (3000+ lines)

**Quick Ref:** `CSA_CPC_SYSTEM_QUICK_REFERENCE_2026-03-19.md` (this file)

**Location:** `t:\hace\.know\topics\caem\`

---

**Audit Status:** COMPLETE  
**CSA Authority:** Constitutional-level classification  
**Effective:** 2026-03-19, 17:00 UTC  
**Next Review:** 2026-04-20 (Phase 1 gate)
