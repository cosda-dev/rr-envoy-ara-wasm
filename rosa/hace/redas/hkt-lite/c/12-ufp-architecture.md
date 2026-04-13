# UFP — Unified Feature Particle Architecture
> Artifact: `12-ufp-architecture.md`
> Layer: Foundation Spec | Status: CANONICAL_DRAFT
> Version: v1.0

---

## Tổng quan

**UFP (Unified Feature Particle)** là **base type fractal** của toàn bộ particle system trong HKT-Lite.

```
UFP = f(type, name, pid, actor, ARA, feh, seal, ...)
```

Mọi particle (RIP, LIP, KIP, KIB, RDP, RAP, REP, RFP, CAP, CEP, CFP, SAP, SEP, SFP, SDP, HIP) đều là **một instance của UFP** với `type` discriminant khác nhau.

```
UFP
├── Cognitive variants:    RIP · LIP · KIP · KIB · RDP
├── Realization variants:  RAP · REP · RFP
├── Crystallized variants: CAP · CEP · CFP  ← UP-128 Binary Header
└── Surface variants:      SAP · SEP · SFP · SDP · HIP
```

> "Fractal" ở đây nghĩa là cấu trúc UFP tự tương tự ở mọi cấp: một CAP chứa reference đến KIP, KIP chứa reference đến RIP — nhưng tất cả đều cùng một schema UFP.

---

## 1. UFP Field Model

```
UFP {
  ── Identity ──────────────────────────────────────────────
  type         : ParticleType     // discriminant enum
  name         : String           // human slug, e.g. "spc-sdme-v1"
  pid          : PID              // Particle ID = hash_tree(feh, type, actor.id)

  ── Authorship ────────────────────────────────────────────
  actor        : ActorRef         // creator — HI | AIA | system

  ── Rights ────────────────────────────────────────────────
  ara          : ARA              // Actor Right Actions (Rust-inspired)

  ── Content Identity ──────────────────────────────────────
  feh          : FEH              // Feature Entity Hash (Merkle tree root)

  ── Immutability ──────────────────────────────────────────
  seal         : Seal | null      // null = mutable; Seal = frozen

  ── Lineage ───────────────────────────────────────────────
  parent_pid   : PID | null       // origin particle
  deps         : [PID]            // declared dependencies

  ── Lifecycle ─────────────────────────────────────────────
  status       : ParticleStatus   // draft → candidate → crystallized → canonical → block
  layer        : LayerID          // cognitive | realization | crystallized | surface
  created_at   : Timestamp
  updated_at   : Timestamp
  crystallized_at : Timestamp | null
}
```

---

## 2. ParticleType Discriminant

```rust
// Rust enum analogy
enum ParticleType {
    // Cognitive layer
    RIP = 0x01,   // Raw Idea Particle
    LIP = 0x02,   // Logic Intent Particle
    KIP = 0x03,   // Knowledge Insight Particle
    KIB = 0x04,   // Knowledge Insight Block (canon KIP)
    RDP = 0x05,   // Reality Demand Particle

    // Realization layer
    RAP = 0x11,   // Realized Artifact Particle
    REP = 0x12,   // Realized Execute Particle
    RFP = 0x13,   // Realized Feature Particle

    // Crystallized layer (requires UP-128)
    CAP = 0x21,   // Cryst Artifact Particle
    CEP = 0x22,   // Cryst Execute Particle
    CFP = 0x23,   // Cryst Feature Particle

    // Surface layer
    SAP = 0x31,   // Surface Artifact Particle
    SEP = 0x32,   // Surface Execute Particle
    SFP = 0x33,   // Surface Feature Particle
    SDP = 0x34,   // Surface Decoration Particle
    HIP = 0x35,   // Hyper Information Particle
}
```

**Encoding rules:**
```
0x0N = Cognitive   (bits: 0000 NNNN)
0x1N = Realization (bits: 0001 NNNN)
0x2N = Crystallized(bits: 0010 NNNN)  ← UP-128 mandatory
0x3N = Surface     (bits: 0011 NNNN)
```

---

## 3. PID — Particle ID

PID là **định danh duy nhất** của một UFP, được derive từ FEH + context.

```
PID = BLAKE3(
    feh             ||   // Feature Entity Hash (32 bytes)
    type_byte       ||   // ParticleType discriminant (1 byte)
    actor_id_bytes  ||   // actor.id encoded (variable)
    created_at_u64       // creation timestamp (8 bytes)
)
→ Output: 32 bytes (truncated to 16 bytes in UP-128 header for space)
```

**PID URI format:**
```
hkt://<layer>/<type_slug>/<lane>/<actor_id>/<name>
                                    ↑
                               resolved via PID registry

Example:
hkt://cognitive/kip/x/t3c.trae/spc-sdme-v1
hkt://crystallized/cap/canon/hi.t3g/spc-sdme-v1
```

---

## 4. FEH — Feature Entity Hash

FEH không chỉ là SHA256 của content. FEH là **Merkle hash tree** encoding toàn bộ identity của particle.

```
FEH = SHA256(
    content_hash  = SHA256(raw_canonical_content),
    type_hash     = SHA256(encode(particle_type)),
    actor_hash    = SHA256(actor.id),
    timestamp_u64 = creation_timestamp_ms,
    parent_feh    = parent.feh   // ZERO_HASH nếu root particle
)
```

### FEH Properties

| Property | Giải thích |
|----------|-----------|
| **Content-addressed** | Nội dung thay đổi → FEH thay đổi → PID mới |
| **Actor-bound** | Cùng content, actor khác → FEH khác |
| **Type-aware** | Promote RIP → KIP → FEH thay đổi (type khác) |
| **Lineage-chained** | FEH chứa parent_feh → implicit Merkle chain |
| **Deterministic** | Same inputs → same FEH always |

### FEH Change Cascade

```
Thay đổi content của RIP-A:
  → new content_hash
  → new FEH(RIP-A')
  → new PID(RIP-A')
  → KIP-B (depends on RIP-A) phải re-validate dep
  → MLB records mutation event
  → SDME updates state
```

---

## 5. ARA — Actor Right Actions

ARA là hệ thống phân quyền lấy cảm hứng từ **Rust ownership & borrowing model**, áp dụng cho tri thức particle.

### 5.1 Rust → ARA Mapping

| Rust Concept | ARA Field | HKT Semantic |
|---|---|---|
| `T` (ownership) | `ar-owner` | Một actor sở hữu particle — có thể seal, transfer, destroy |
| `&mut T` (mutable borrow) | `ar-operate` | Write access với **lease** (thời gian giới hạn) |
| `&T` (immutable borrow) | `ar-connect` | Read-only reference, tạo dependency edge |
| `T.clone()` | `ar-copyright` | Quyền derive particle mới từ particle này |
| `move` semantic | `ar-owner.transfer()` | Chuyển ownership sang actor khác |
| `lifetime 'a` | `ara.lease.duration` | Borrow có thời hạn rõ ràng |
| `drop` (end of scope) | `seal` event | Particle trở thành immutable — không bao giờ recover |
| `Send` (cross-thread) | `ar-teleport` | Quyền QITE-teleport across semantic contexts |
| `Sync` (shared ref) | `ar-connect` (multi) | Nhiều actor cùng read/reference |

### 5.2 ARA Schema

```yaml
ARA:
  ar_owner:
    type: ActorRef              # Exactly ONE actor owns a particle
    rights:
      - seal_particle           # Freeze particle permanently
      - transfer_ownership      # "move" to another actor
      - destroy_draft           # Delete from x/ lane (only if unsealed)
      - grant_operate_lease     # Issue ar-operate leases
      - revoke_operate_lease    # Revoke outstanding leases
    invariant: "EXACTLY ONE owner at all times"
    rust_analogy: "T — owned value"

  ar_operate:
    type: OperateLease[]        # Zero or more time-bounded leases
    lease:
      holder: ActorRef
      granted_by: ActorRef      # Must be ar_owner
      scope: [allowed_mutations]
      valid_until: Timestamp    # MANDATORY — no indefinite leases
      exclusive: bool           # true = mutable borrow (only one at a time)
    constraint: >
      IF exclusive = true → only ONE ar_operate lease may be active.
      Multiple non-exclusive leases allowed (read intent).
    rust_analogy: "&mut T with lifetime"

  ar_copyright:
    type: CopyrightPolicy
    fields:
      attribution: required | optional | none
      derive_allowed: bool      # Can others create child particles?
      commercial_use: bool
      share_alike: bool         # Derived works must share same ARA
    rust_analogy: "Clone trait — explicitly opt-in"

  ar_connect:
    type: ConnectPolicy
    allowed_actors: ActorFilter   # who | any | domain:<d> | none
    allowed_edge_types: [EdgeType]  # depends_on | refines | supersedes...
    max_in_degree: int | unlimited
    rust_analogy: "&T — immutable borrow / Sync"

  ar_teleport:
    type: TeleportPolicy
    allowed_actors: ActorFilter
    allowed_perspectives: [PerspectiveID]   # which QITE lenses allowed
    record_teleport: bool       # audit trail for each teleport
    rust_analogy: "Send — can cross context boundaries"

  ar_actions:
    type: CustomAction[]        # Extensible — for future rights
    action:
      id: ActionID
      description: String
      allowed_actors: ActorFilter
      requires_seal: bool
```

### 5.3 ARA Lifecycle (Rust Drop analogy)

```
[DRAFT]  ar_owner = creator
         ar_operate leases can be issued
         ar_connect open (by policy)
         FEH can change → new PID

    ↓  Owner calls: crystallize()

[CRYSTALLIZED]
         ar_owner = original creator (preserved)
         ar_operate leases: ALL REVOKED (no more mutations)
         ar_connect: still allowed (references)
         ar_teleport: allowed
         FEH frozen ← immutable

    ↓  HI or quorum: seal()  →  "Rust drop"

[SEALED / CANONICAL]
         ar_owner: transferred to CANONICAL_AUTHORITY
         ar_operate: PERMANENTLY REVOKED
         ar_connect: open
         ar_copyright: locked
         seal.hash written to UP-128 header
         Stored in FRBE as C-block
         ← IRREVERSIBLE
```

### 5.4 ARA Borrow Checker (compile-time analogy)

HKT-Lite engine thực hiện **ARA borrow checking** trước khi cho phép mutations:

```
RULE 1 — Exclusive Mutable Borrow:
  IF ar_operate[exclusive=true] exists THEN
    REJECT any new ar_operate lease
    REJECT any mutation from non-lease-holder
  → Giống Rust: không thể có 2 &mut T đồng thời

RULE 2 — Immutable Borrow While Mutably Borrowed:
  IF ar_operate[exclusive=true] active THEN
    ar_connect.read still allowed (read-only OK)
    ar_teleport still allowed (read-only)
  → Giống Rust: &T OK cùng &mut T? KHÔNG trong Rust
  → HKT: teleport (read-only) được phép, nhưng connect (write edge) bị block

RULE 3 — Ownership Uniqueness:
  ar_owner.count MUST = 1 at ALL times
  Transfer = atomic swap (no gap)
  → Giống Rust: move semantics — compiler ensures no use-after-move

RULE 4 — Lease Expiry:
  IF lease.valid_until < now THEN
    lease auto-revoked
    SDME updates state
    MLB records expiry event
  → Giống Rust: lifetime ends at scope exit

RULE 5 — Sealed = Dropped:
  IF seal != null THEN
    ar_operate = EMPTY (all leases void)
    ar_owner → CANONICAL_AUTHORITY
    FEH immutable
  → Giống Rust: value dropped — cannot use again
```

---

## 6. UFP Fractal Property

"Fractal" nghĩa là UFP schema **tự nhúng vào chính nó** qua lineage:

```
CAP (UFP{type=CAP, pid=P3})
  ├── parent_pid → KIP (UFP{type=KIP, pid=P2})
  │     ├── parent_pid → LIP (UFP{type=LIP, pid=P1})
  │     │     └── parent_pid → RIP (UFP{type=RIP, pid=P0})
  │     └── deps: [RDP (UFP{type=RDP, pid=Pd})]
  └── deps: [CEP (UFP{type=CEP, pid=Pe})]
```

Mọi node trong graph đều cùng schema UFP. Đây là **homogeneous knowledge graph** — không cần special-case từng particle type ở tầng storage hay query.

### Fractal Invariants

```
∀ UFP p:
  1. p.feh = hash(p.content, p.type, p.actor, p.parent.feh)
  2. p.pid = hash(p.feh, p.type, p.actor)
  3. IF p.parent_pid != null:
       p.layer >= parent.layer  // không bao giờ regress layer
  4. IF p.seal != null:
       p.feh MUST equal seal.content_feh  // sealed state matches
  5. p.ara.ar_owner MUST exist (never orphan)
```

---

## 7. UFP Promotion Flow (type upgrade)

Promote một UFP sang type khác (ví dụ: KIP → CAP) tạo ra một **UFP mới** chứ không mutate UFP cũ.

```
Promote KIP → CAP:

new_UFP = UFP {
  type      = CAP,                          // ← new type
  name      = old_KIP.name,                 // preserved
  pid       = hash(new_feh, CAP, old_KIP.actor),  // ← new PID
  actor     = old_KIP.actor,               // preserved
  ara       = ARA {
    ar_owner  = CANONICAL_AUTHORITY,        // ← transferred
    ar_operate = [],                        // ← all revoked
    ...
  },
  feh       = hash(old_KIP.content, CAP, ...),  // ← new FEH (type changed)
  seal      = new_Seal(hi.t3g),            // ← sealed at promotion
  parent_pid = old_KIP.pid,               // ← lineage preserved
  deps      = old_KIP.deps,               // ← inherited
  status    = canonical,
  layer     = crystallized
}

// old KIP: unchanged, still exists in KGI
// Edge added: old_KIP --[crystallizes_to]--> new_CAP
```

---

## 8. UFP trong Storage

| State | Storage | Format | FEH State |
|-------|---------|--------|-----------|
| draft / candidate | SRBE sandbase | `.ail` (AIL text) | mutable |
| crystallized | SRBE → pending FRBE | `.ail` + UP-128 generated | frozen |
| canonical | FRBE (C-block) | compiled `.ae/.wasm` + UP-128 | frozen |
| block | PLB (cloud ledger) | C-block hash anchored | frozen forever |
