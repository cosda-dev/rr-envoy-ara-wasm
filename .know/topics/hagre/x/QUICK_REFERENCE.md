# SANDBASE × HAGRE: QUICK REFERENCE GUIDE
## Era 5 Integration Architecture at a Glance

---

## 🎯 ONE-LINER

**Hagre** (PostgreSQL 16 + pgvector) handles queries & transactions locally.  
**Sandbase** (QCA v2.0, ASD paths) handles distributed blob storage.  
**ADT-Hagre** (Rust FFI + Python) bridges them with size-based partitioning.

---

## 📊 LAYERED ARCHITECTURE

```
┌─────────────────────────────────────────┐
│  RC Applications (Intentions, NestBrain)│
└────────────────┬────────────────────────┘
                 │
                 ▼
        ┌────────────────────┐
        │  ADT-Hagre Adapter │
        │ (Projection Layer) │
        └────────────┬───────┘
             ┌──────┴──────┐
             ▼             ▼
        HAGRE          SANDBASE
     (PostgreSQL)   (Multi-Cloud)
        Queries      Storage
```

---

## 🔀 DATA ROUTING

| Data Type | Hagre | Sandbase | Rationale |
|-----------|-------|----------|-----------|
| Metadata | ✅ Always | — | Query performance |
| Small objects (< 10 MB) | ✅ | — | Faster access |
| Large blobs (≥ 10 MB) | — | ✅ | Storage efficiency |
| Media files | — | ✅ | Specialized storage |

**Rule:** `size_bytes < BLOB_THRESHOLD (10 MB)` → Hagre else Sandbase

---

## 🏺 REALITY SHARDS IN SANDBASE

### **Path Hierarchy**
```
/ASD/SB/
├── S/ (Structured)
│   └── L/ (Local)
│       └── reality-shards/
│           └── a1b2c3d4-meta-v1.json    ← Metadata
├── F/ (File)
│   ├── L/ (Local)
│   │   └── qca-sb-sn-{hash}             ← Local blob
│   ├── C/ (Cloud)
│   │   └── qca-sb-s3-{hash}             ← S3 blob
│   └── D/ (Decentralized)
│       └── qca-sb-ip-{hash}             ← IPFS blob
```

### **QCA Addresses**
```
Format: qca://<PROVIDER>-<HASH>

Examples:
  qca://sn-a1b2c3d4000     (SandNode local)
  qca://s3-xyz789def       (AWS S3)
  qca://gs-abc123          (Google GCS)
  qca://ip-ipfs-cid        (IPFS)
  qca://ar-arweave123      (Arweave)
```

---

## 🔄 PROJECTION FLOW

```
Input: HagreCommitEvent (commit_id, shard_id, mutations, consent_proof)
                         ↓
                    [Route]
                    /      \
            Metadata/Small   Large Blob
                    ↓         ↓
                  Hagre      Sandbase
                   SQL        Write
                    ↓         ↓
                  [Merge Results]
                         ↓
                 [Update Manifest]
                         ↓
Output: ProjectionResult (status, mutations_applied, latency_ms)
```

---

## 📋 MANIFEST STRUCTURE

```json
{
  "manifest_version": "v1.2",
  "manifest_qca": "qca://sn-manifest-abc123",
  "reality_shard_id": "a1b2c3d4000",
  "current_version": 3,
  
  "parts": [
    {
      "type": "metadata",
      "qca": "qca://sn-meta-v1",
      "size_bytes": 2048,
      "timestamp": "2025-01-15T10:00:00Z"
    },
    {
      "type": "history",
      "version": 1,
      "qca": "qca://sn-hist-v1",
      "size_bytes": 1000000
    },
    {
      "type": "history",
      "version": 2,
      "qca": "qca://s3-us-west-2-xyz",
      "size_bytes": 500000000
    }
  ],
  
  "authority": {
    "id": "ajo-sodina-era5",
    "timestamp": "2025-01-15T11:00:00Z",
    "signature": "0xabcd..."
  }
}
```

**Purpose:** Catalog of all versions/parts for recovery and consistency checks

---

## ⚡ FAILOVER PATTERN

### **Scenario: Hagre Down**

```
Write Request
    ↓
Try Hagre (timeout)
    ↓
[Fallback] Read manifest from Sandbase
    ↓
Determine current version
    ↓
Read metadata from /ASD/SB/S/L/reality-shards/*
    ↓
↓ Serve queries in read-only mode (stale data)
↓ Queue writes for replay when Hagre recovers
```

### **Recovery: Rebase**

```
Hagre recovers
    ↓
Apply queued mutations in order
    ↓
Verify manifest authority signature
    ↓
Update manifest with new version
    ↓
Resume normal operation
```

---

## 🔒 CONSENT & AUTHORITY

### **Binding**
- Every commit signed with AJO authority key
- ADT-Hagre validates signature before projection
- Manifest signed by authority (prevents tampering)

### **Flow**
```
1. Client creates commit with mutations
2. Client signs with AJO private key → consent_proof
3. ADT-Hagre receives event
4. Validate: consent_proof is valid signature
5. Reject if invalid
6. Accept and project if valid
7. Manifest authority field updated
```

---

## 📊 PERFORMANCE TARGETS

| Operation | Target | Notes |
|-----------|--------|-------|
| Commit → Hagre + Sandbase | p50: 50ms | Small blob |
| Commit → Hagre only | p50: 20ms | Metadata only |
| Commit → Sandbase only | p50: 100ms | Large blob |
| Blob read from Hagre | < 50ms | Random access |
| Blob read from S3 | < 500ms | Depends on region |
| Blob read from IPFS | < 2s | Cold start |
| Failover detection | < 5s | Connection timeout |
| Rebase per commit | < 100ms | Replay mutation |

---

## 🛠️ KEY COMPONENTS

### **Rust FFI Bridge**
```
├── lib.rs          → FFI entry points
├── projector.rs    → Main engine
├── router.rs       → Size-based partitioning
├── consent.rs      → AJO signature validation
├── qca.rs          → QCA generation & parsing
├── manifest.rs     → Manifest catalog ops
└── types.rs        → Type definitions
```

### **Python Orchestrator**
```
orch.py
├── Load Rust FFI library
├── SrbeOrchestrator class
├── process_commit(event) → result
├── get_manifest(shard_id) → manifest
└── Metrics tracking
```

### **Examples**
```
basic_projection.py         → Simple commit
failover_recovery.py        → Fallback patterns
manifest_operations.py      → Catalog inspection
```

---

## 🚀 GETTING STARTED

### **1. Build**
```bash
cd adt-hagre/rust
cargo build --release
# → target/release/libadt_hagre.so
```

### **2. Configure**
```bash
export HAGRE_DB_URL=postgresql://user:pass@localhost/reda
export SANDBASE_ROOT=/asd/sb
export AUTHORITY_ID=ajo-sodina-era5
```

### **3. Run**
```bash
python examples/basic_projection.py
```

### **4. Integrate**
```python
from soul.orch import SrbeOrchestrator

orch = SrbeOrchestrator("libadt_hagre.so")
result = orch.process_commit({
    "commit_id": b"...",
    "shard_id": b"...",
    "mutations": [...],
    "consent_proof": b"..."
})
```

---

## 📝 ENVIRONMENT VARIABLES

```bash
HAGRE_DB_URL                    # PostgreSQL connection
SANDBASE_ROOT                   # /ASD/SB path
AUTHORITY_ID                    # AJO authority name
ADT_HAGRE_BLOB_THRESHOLD        # 10 MB default
ADT_HAGRE_LOG_LEVEL             # info|debug|error
ADT_HAGRE_PROJECTION_TIMEOUT_MS # 5000 ms default
```

---

## 🔍 MONITORING

### **Key Metrics**
- `projection_latency_ms_p50/p95/p99`
- `mutations_routed_to_hagre`
- `mutations_routed_to_sandbase`
- `consent_validation_success_rate`
- `manifest_update_latency_ms`
- `failover_detection_count`
- `rebase_latency_ms`

### **Alerts**
```
ProjectionLatencyHigh        → p95 > 500ms
ConsentValidationSpike      → > 5% failures
SandbaseWriteError          → Any write failure
ManifestIntegrityFailure    → Signature invalid
```

---

## 🎓 ALLIA INTEGRATION

**DNA:** QCA addressing (content-based, deterministic)  
**Core:** Projection engine (router, consent, QCA, manifest)  
**IO:** Hagre writes + Sandbase writes (parallel)  
**MOD:** Consent validation module (AJO binding)  

Follows ALLIA abstraction patterns throughout.

---

## 📚 DOCUMENTATION MAP

| Document | Purpose | Audience |
|----------|---------|----------|
| [SANDBASE_HAGRE_INTEGRATION_ARCHITECTURE.ail](./SANDBASE_HAGRE_INTEGRATION_ARCHITECTURE.ail) | Complete technical specification | Architects, engineers |
| [PHASE_E_INTEGRATION_CHECKLIST.ail](./PHASE_E_INTEGRATION_CHECKLIST.ail) | Execution plan with 60+ checkpoints | Project managers, QA |
| [adt-hagre/README.md](../me/srbe/adt-hagre/README.md) | Developer setup guide | Engineers |
| SANDBASE_HAGRE_SUMMARY.ail | Executive summary | Leadership/CSA |
| **← This file** | Quick reference | Everyone |

---

## ❓ FAQ

**Q: Why Hagre for metadata?**  
A: PostgreSQL is optimized for OLAP queries. Hagre fits naturally.

**Q: Why Sandbase for blobs?**  
A: Multi-cloud abstraction handles replication & failover automatically.

**Q: What if both fail?**  
A: Manifest acts as fence. Read from manifest (stale), write queued for replay.

**Q: How does consent binding work?**  
A: Every commit signed by AJO. ADT-Hagre validates signature before accepting.

**Q: Can I use a lower threshold (smaller than 10 MB)?**  
A: Yes, set `ADT_HAGRE_BLOB_THRESHOLD=5242880` for 5 MB threshold.

**Q: What happens during failover to Sandbase?**  
A: Read-only mode using manifest metadata. Writes queued locally.

**Q: How do I scale this?**  
A: Phase F (Production Scaling) covers multi-region, caching, gossip.

---

## 🎯 NEXT STEPS

→ **Phase E Execution** (2 weeks)  
→ **Phase F Scaling** (Q2 2025)  
→ **Production** (Q3 2025)  

---

**Quick Links:**
- Architecture: [SANDBASE_HAGRE_INTEGRATION_ARCHITECTURE.ail](./SANDBASE_HAGRE_INTEGRATION_ARCHITECTURE.ail)
- Checklist: [PHASE_E_INTEGRATION_CHECKLIST.ail](./PHASE_E_INTEGRATION_CHECKLIST.ail)
- Code: [t:\hace\partners\hace\engine\me\srbe\adt-hagre\](../../me/srbe/adt-hagre/)
- Examples: [examples/](../../me/srbe/adt-hagre/examples/)

**Questions?** See architecture docs or contact ADT-Hagre team.
