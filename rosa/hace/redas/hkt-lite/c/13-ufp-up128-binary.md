# UP-128 — Unified Particle Binary Header (UFP Edition)
> Artifact: `13-ufp-up128-binary.md`
> Layer: Physical Spec | Status: CANONICAL_DRAFT

---

## Tổng quan

**UP-128** là binary header **128 bytes** bắt buộc cho mọi crystallized UFP (CAP, CEP, CFP).

Header này cho phép **ARE loader** xác thực và nạp particle mà không cần đọc payload — giống ELF header cho binary execution.

---

## 1. Memory Layout (128 bytes)

```
Offset  Size  Field                Description
───────────────────────────────────────────────────────────────────────
 0x00    3     magic                "UFP" = 0x55 0x46 0x50
 0x03    1     version              Header format version (current: 0x01)
──── Identity (4 bytes) ────────────────────────────────────────────────
 0x04    2     particle_type        ParticleType enum (uint16_le)
 0x06    1     layer                Layer enum (0x02=crystallized mandatory)
 0x07    1     status               Status enum
──── Feature Entity Hash (32 bytes) ────────────────────────────────────
 0x08   32     feh                  SHA256 Merkle tree root
──── Particle ID (16 bytes) ────────────────────────────────────────────
 0x28   16     pid                  BLAKE3(feh||type||actor||ts)[0:16]
──── Actor & ARA (18 bytes) ────────────────────────────────────────────
 0x38   12     actor_id_hash        SHA256(actor.id)[0:12]
 0x44    1     ara_perm_mask        ARA permissions bitmap (see §2)
 0x45    1     ara_flags            ARA behavioral flags (see §3)
 0x46    2     ara_lease_ttl        Operate lease remaining (minutes, 0=none)
──── Seal (16 bytes) ───────────────────────────────────────────────────
 0x48   16     seal_hash            SHA256(seal_record)[0:16] or ZERO
──── Lineage (12 bytes) ────────────────────────────────────────────────
 0x58    8     parent_pid           parent.pid[0:8] or ZERO
 0x60    2     dep_count            Number of declared deps (uint16_le)
 0x62    2     _pad_lineage         Reserved (0x00 0x00)
──── Payload Routing (8 bytes) ─────────────────────────────────────────
 0x64    4     payload_offset       Byte offset to payload (uint32_le)
 0x68    4     payload_size         Payload size in bytes (uint32_le)
──── Timestamps (8 bytes) ──────────────────────────────────────────────
 0x6C    4     created_at           Unix timestamp seconds (uint32_le)
 0x70    4     crystallized_at      Unix timestamp seconds (uint32_le)
──── Reserved (14 bytes) ───────────────────────────────────────────────
 0x74   14     _reserved            0x00 padding (future extensions)
──── Checksum (2 bytes) ────────────────────────────────────────────────
 0x82    2     header_crc16         CRC16 of bytes [0x00..0x81]
───────────────────────────────────────────────────────────────────────
TOTAL: 0x84 = 132 bytes

NOTE: Padded to 128-byte aligned block → effective header block = 128 bytes
      Bytes 0x80..0x83 = checksum + 2 reserved = fills last 4 bytes of block
```

> **Note:** Header được thiết kế để align với 64-byte cache line × 2 = 128 bytes, plus 4 bytes checksum block.

---

## 2. ARA Permission Mask (1 byte bitmap)

```
Bit 7 (MSB)  ar_owner_flag      1 = payload actor IS the ar_owner
Bit 6        ar_operate_active  1 = at least one ar_operate lease active
Bit 5        ar_copyright       1 = derive/clone allowed
Bit 4        ar_connect_open    1 = any actor may create dep edges
Bit 3        ar_teleport_open   1 = any actor may QITE-teleport this
Bit 2        ar_hi_authority    1 = HI authority override present
Bit 1        ar_quorum_sealed   1 = sealed via AIA quorum (not HI direct)
Bit 0 (LSB)  ar_actions_ext     1 = extended ar_actions[] in payload metadata
```

**Ví dụ canonical CAP (HI-sealed, open to all):**
```
ar_owner_flag    = 1  (header actor = canonical authority)
ar_operate_active= 0  (no leases — sealed)
ar_copyright     = 1  (derive allowed, with attribution)
ar_connect_open  = 1  (any can reference)
ar_teleport_open = 1  (QITE teleport open)
ar_hi_authority  = 1  (HI sealed)
ar_quorum_sealed = 0
ar_actions_ext   = 0

→ ara_perm_mask = 1011_1110 = 0xBE
```

**Ví dụ draft CEP (exclusive operate lease active):**
```
ar_owner_flag    = 1  (owner = trae)
ar_operate_active= 1  (trae has exclusive lease)
ar_copyright     = 0
ar_connect_open  = 1  (references ok)
ar_teleport_open = 0  (locked during exclusive operate)
ar_hi_authority  = 0
ar_quorum_sealed = 0
ar_actions_ext   = 0

→ ara_perm_mask = 1110_1000 = 0xE8... wait
→ bits: 1=1, 1=1, 0=0, 1=1, 0=0, 0=0, 0=0, 0=0
→ 0b11010000 = 0xD0

Note: ara_lease_ttl field = remaining minutes on exclusive lease
```

---

## 3. ARA Flags (1 byte)

```
Bit 7  transfer_locked    1 = ar_owner cannot be transferred (pinned)
Bit 6  copyright_share_alike 1 = derived particles MUST carry same ARA
Bit 5  connect_domain_only   1 = ar_connect restricted to same domain
Bit 4  teleport_audit     1 = each teleport MUST be logged to MLB
Bit 3  lease_auto_renew   1 = operate lease auto-renews if owner confirms
Bit 2  feh_strict         1 = FEH validation MUST pass for any load
Bit 1  dep_ordered        1 = deps MUST be loaded in declared order
Bit 0  _reserved
```

---

## 4. C Implementation Reference

```c
#include <stdint.h>

// Magic constant
#define UFP_MAGIC_0  0x55  // 'U'
#define UFP_MAGIC_1  0x46  // 'F'
#define UFP_MAGIC_2  0x50  // 'P'
#define UFP_VERSION  0x01

// ParticleType enum (uint16)
#define PT_RIP  0x0001
#define PT_LIP  0x0002
#define PT_KIP  0x0003
#define PT_KIB  0x0004
#define PT_RDP  0x0005
#define PT_RAP  0x0011
#define PT_REP  0x0012
#define PT_RFP  0x0013
#define PT_CAP  0x0021
#define PT_CEP  0x0022
#define PT_CFP  0x0023
#define PT_SAP  0x0031
#define PT_SEP  0x0032
#define PT_SFP  0x0033
#define PT_SDP  0x0034
#define PT_HIP  0x0035

// Layer enum (uint8)
#define LAYER_COGNITIVE     0x01
#define LAYER_REALIZATION   0x02
#define LAYER_CRYSTALLIZED  0x03   // mandatory for CAP/CEP/CFP
#define LAYER_SURFACE       0x04

// Status enum (uint8)
#define STATUS_DRAFT         0x01
#define STATUS_CANDIDATE     0x02
#define STATUS_CRYSTALLIZED  0x03
#define STATUS_CANONICAL     0x04
#define STATUS_BLOCK         0x05

// ARA Permission Mask bits
#define ARA_OWNER_FLAG       (1 << 7)
#define ARA_OPERATE_ACTIVE   (1 << 6)
#define ARA_COPYRIGHT        (1 << 5)
#define ARA_CONNECT_OPEN     (1 << 4)
#define ARA_TELEPORT_OPEN    (1 << 3)
#define ARA_HI_AUTHORITY     (1 << 2)
#define ARA_QUORUM_SEALED    (1 << 1)
#define ARA_ACTIONS_EXT      (1 << 0)

// ARA Flags bits
#define ARAF_TRANSFER_LOCKED    (1 << 7)
#define ARAF_SHARE_ALIKE        (1 << 6)
#define ARAF_CONNECT_DOMAIN     (1 << 5)
#define ARAF_TELEPORT_AUDIT     (1 << 4)
#define ARAF_LEASE_AUTO_RENEW   (1 << 3)
#define ARAF_FEH_STRICT         (1 << 2)
#define ARAF_DEP_ORDERED        (1 << 1)

#pragma pack(push, 1)
typedef struct {
    // Magic + Version [0x00..0x03]
    uint8_t  magic[3];
    uint8_t  version;

    // Identity [0x04..0x07]
    uint16_t particle_type;   // little-endian
    uint8_t  layer;
    uint8_t  status;

    // Feature Entity Hash [0x08..0x27]
    uint8_t  feh[32];

    // Particle ID [0x28..0x37]
    uint8_t  pid[16];

    // Actor & ARA [0x38..0x49]
    uint8_t  actor_id_hash[12];
    uint8_t  ara_perm_mask;
    uint8_t  ara_flags;
    uint16_t ara_lease_ttl;   // minutes remaining, little-endian

    // Seal [0x4A..0x59]
    uint8_t  seal_hash[16];

    // Lineage [0x5A..0x65]
    uint8_t  parent_pid[8];
    uint16_t dep_count;       // little-endian
    uint8_t  _pad_lineage[2];

    // Payload Routing [0x66..0x6D]
    uint32_t payload_offset;  // little-endian
    uint32_t payload_size;    // little-endian

    // Timestamps [0x6E..0x75]
    uint32_t created_at;      // Unix seconds, little-endian
    uint32_t crystallized_at; // Unix seconds, little-endian

    // Reserved [0x76..0x7F]
    uint8_t  _reserved[10];

    // Checksum [0x80..0x81]
    uint16_t header_crc16;    // CRC16/CCITT of [0x00..0x7F]

    // Alignment pad [0x82..0x83]
    uint8_t  _align[2];

} UP128_Header;
#pragma pack(pop)

// Static assertion
_Static_assert(sizeof(UP128_Header) == 132, "UP128_Header must be 132 bytes");
// Note: First 128 bytes = cache-aligned header block
//       Bytes 128-131 = checksum + alignment
```

---

## 5. Validation Algorithm

ARE loader thực hiện các bước sau khi load một UFP binary:

```python
def validate_up128(header_bytes: bytes) -> ValidationResult:
    h = parse_up128(header_bytes)

    # Step 1: Magic check
    assert h.magic == b"UFP", "Invalid magic"
    assert h.version == 0x01, f"Unknown version: {h.version}"

    # Step 2: Type consistency
    assert h.particle_type in VALID_PARTICLE_TYPES
    expected_layer = get_expected_layer(h.particle_type)
    assert h.layer == expected_layer, "Layer/type mismatch"

    # Step 3: Crystallized layer requires seal
    if h.layer == LAYER_CRYSTALLIZED:
        assert h.seal_hash != ZERO_16, "Crystallized particle must be sealed"
        assert h.status >= STATUS_CRYSTALLIZED

    # Step 4: FEH validation (if ARAF_FEH_STRICT set)
    if h.ara_flags & ARAF_FEH_STRICT:
        payload = read_payload(h.payload_offset, h.payload_size)
        expected_feh = compute_feh(payload, h.particle_type, h.actor_id_hash)
        assert h.feh == expected_feh, "FEH mismatch — content tampered"

    # Step 5: PID derivation check
    expected_pid = blake3(h.feh + h.particle_type.bytes + h.actor_id_hash
                          + h.created_at.bytes)[:16]
    assert h.pid == expected_pid, "PID mismatch"

    # Step 6: ARA consistency
    if h.ara_perm_mask & ARA_OPERATE_ACTIVE:
        # If operate lease active, teleport must be restricted
        # (Rust: can't Send &mut T without Sync)
        if not (h.ara_flags & ARAF_TELEPORT_AUDIT):
            assert not (h.ara_perm_mask & ARA_TELEPORT_OPEN), \
                "TELEPORT_OPEN while exclusive operate active — ARA violation"

    # Step 7: CRC16 header integrity
    computed_crc = crc16_ccitt(header_bytes[0:128])
    assert h.header_crc16 == computed_crc, "Header CRC mismatch"

    # Step 8: Dep ordering (if flag set)
    if h.ara_flags & ARAF_DEP_ORDERED:
        deps = load_dep_table(h.payload_offset)
        assert len(deps) == h.dep_count
        # Deps must be loaded in declared order by ARE loader

    return ValidationResult.OK
```

---

## 6. UP-128 → Payload Layout

Sau 132-byte header block là **payload**:

```
[0x00..0x83]  UP-128 Header (132 bytes)
[0x84..N   ]  Payload

Payload structure (determined by particle_type):
  CAP → AIL metadata block + compiled artifact binary
  CEP → AIL metadata block + .ae execution unit
  CFP → AIL metadata block + .wasm module
  HIP → lineage graph serialized (CBOR)

AIL metadata block (at payload_offset):
  {
    "ail_version": "1.0",
    "full_pid":    "<32-byte PID hex>",
    "full_actor":  "<actor.id>",
    "ara_detail":  { ... full ARA object ... },
    "deps":        ["<pid1>", "<pid2>", ...],
    "tags":        ["t:infra.storage", ...],
    "seal_detail": { "by": "hi.t3g", "ts": "...", "sig": "..." },
    "name":        "spc-sdme-v1",
    "created_at":  "2025-01-01T00:00:00Z"
  }
```

---

## 7. Tóm tắt — UFP + UP-128 Flow

```
[RIP/LIP ở x/ lane]
  ↓ actor creates UFP{type=KIP, ara.ar_owner=actor, feh=hash(...), seal=null}
  ↓ store: SRBE as .ail

[KIP crystallization]
  ↓ APE Compiler generates UP-128 header
  ↓ type promoted: KIP → CAP
  ↓ ara.ar_owner transferred → CANONICAL_AUTHORITY
  ↓ ara.ar_operate leases REVOKED
  ↓ seal.hash written to UP-128.seal_hash
  ↓ FEH frozen

[CAP canonical]
  ↓ UP-128 header + payload written to FRBE as C-block
  ↓ PLB records: {block_id, feh, pid, actor, crystallized_at}
  ↓ ARE can load via: validate_up128() → load_payload()
  ↓ QITE can resolve via PID → RRP path → C-block → UP-128
```
