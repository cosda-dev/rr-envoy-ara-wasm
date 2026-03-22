# Transport & Teleport Commands (Pentad)

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CSA, CTO  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d\teleport-commands.md`  
> **Related:** ASOD v1.3.0 Transportation Subsystem

---

## Overview

Teleport is the **5-particle transportation mechanism** that moves entities across devices while maintaining state coherence and authority safety.

### The Pentad (5 Particles)

1. **Function Teleport** (`fn`) - Code/logic transfer
2. **Contract Teleport** (`co`) - Authority binding
3. **Execution Teleport** (`ex`) - In-flight action state
4. **Reality Teleport** (`re`) - Complete device state
5. **Pre-flight Check** (`pre`) - Validation before transport

---

## 1. Function Teleport (`hacer tp:fn`)

Transport FEM/CEP from one device to another.

### `hace teleport:fn <fap> --to <device_id> [--verify] [--cache]`

**Parameters:**
```
fap                 Function App Path (e.g., mod-aar-payment)
--to <device_id>    Target device identifier
--verify            Verify FEH on destination
--cache             Cache locally for reuse
--async             Background transfer
--priority <level>  Transfer priority
```

**Process:**
```
1. Source device:
   - Lock CEP (immutable)
   - Compute FEH hash
   - Compress payload
   - Sign with source key

2. Network:
   - Encrypted transport (TLS)
   - Checksum validation
   - Retry on failure

3. Destination device:
   - Verify FEH matches
   - Check disk space
   - Validate signature
   - Extract to are://rew/<fap>/

4. Registration:
   - Register in dyloader
   - Update ARE runtime
   - Notify caller
```

**Example:**
```bash
$ hace teleport:fn mod-aar-payment --to device-remote-001 --verify

Teleporting Function:
  Source FEP: mod-aar-payment
  Target: device-remote-001
  FEH: 0xA1B2C3D4...
  Size: 2.3 MB

┌────────────────────────────┐
│ Transport Progress         │
├────────────────────────────┤
│ Compress   ████████░░ 80%  │
│ Upload     ████░░░░░░ 40%  │
│ Verify     ░░░░░░░░░░ 0%   │
└────────────────────────────┘

✓ Transfer complete (3.2s)
✓ FEH verified: MATCH
✓ Registered in dest ARE
```

---

## 2. Contract Teleport (`hacer tp:co`)

Transport authority contract/binding.

### `hace teleport:co <contract_id> --to <device_id> [--with-payload]`

**Parameters:**
```
contract_id          Contract identifier
--to <device_id>     Target device
--with-payload       Include associated data
--key-exchange       Establish encryption key
--expiry <duration>  Contract expiry at destination
```

**What moves:**
- Access rights (tickets, scopes)
- Authority delegation
- Franchise agreements
- Ownership proofs
- Not: Private keys

**Security:**
```
1. Source device:
   - Sign contract with authority key
   - Generate destination-specific ticket
   - Encrypt sensitive fields
   - Create proof-of-delegation

2. Network:
   - Encrypted channel
   - Replay protection
   - Timestamp validation

3. Destination device:
   - Verify signature
   - Check expiry window
   - Activate authority
   - Log in ledger
```

---

## 3. Execution Teleport (`hacer tp:ex`)

Transport in-flight ArAction state.

### `hace teleport:ex <action_id> --to <device_id> [--at-step <n>] [--checkpoint]`

**Use case**: Migrate computation to another device mid-execution.

**Parameters:**
```
action_id            ArAction ID
--to <device_id>     Target device
--at-step <n>        Resume from step (1-14)
--checkpoint         Save intermediate state
--continue           Auto-continue execution
```

**Process:**
```
1. Freezing @ step N:
   - Save execution context
   - Capture memory state
   - Hash state snapshot
   - Sign with k.mother

2. Transport:
   - Compress checkpoint
   - Encrypted channel
   - Verify destination ARE ready
   - Atomic commit or rollback

3. Resume @ destination:
   - Verify state hash
   - Restore execution context
   - Bind to destination k.mother
   - Continue from step N+1

4. Reconcile:
   - Compare post-execution state
   - Verify determinism
   - Ledger update (single entry)
```

**Example:**
```bash
$ hace teleport:ex ACT-2026-A1B2 --to device-fast --at-step 10 --continue

Freezing execution:
  Action: ACT-2026-A1B2
  Current step: 9 (State Access Gate)
  Context size: 512 KB
  Checksum: 0xCHK...

Transporting to device-fast...
  ├─ Compress: OK
  ├─ Encrypt: OK
  └─ Verify destination: OK

✓ Execution paused & frozen

Resuming @ device-fast:
  ├─ Restore context: OK
  ├─ Verify state hash: MATCH
  ├─ Step 10: AtomEngine.execute
  ├─ Step 11: Reconcile
  ├─ Step 12: Ticket Consume
  ├─ Step 13: Resource Release
  └─ COMPLETE

✓ Action finished on device-fast
✓ Result reconciled with original
✓ Ledger: Single TELEPORT+COMPLETE entry
```

---

## 4. Reality Teleport (`hacer tp:re`)

Complete device state transfer - **nuclear option**.

### `hace teleport:re --to <device_id> [--full] [--incremental] [--verify]`

**Use case**: Full device migration, backup restoration.

**Authority:** T4+ (Governance required)

**Process:**
```
1. Snapshot phase (source):
   - Freeze all MDA/RDA
   - Snapshot file system
   - Dump ARE memory state
   - Export ARE state tree
   - Generate master hash
   - Cryptographically sign

2. Transport phase:
   - Compress entire state (100GB+)
   - Encrypted streaming
   - Checksum every 1GB
   - Rebuild on destination
   - Atomic swap

3. Restore phase (destination):
   - Verify checksums
   - Restore file system
   - Inject state tree
   - Boot ARE with state
   - Verify master hash
   - Run invariant checks

4. Finalization:
   - Update device registry
   - Notify PKI
   - Ledger entry (immutable)
   - Old device marked as offline
   - New device marked as active
```

**Safety:**
- No data loss guarantee
- Atomic state transfer
- Ledger records full chain
- Old device cryptographically sealed
- Resurrection not possible

**Example:**
```bash
$ hace teleport:re --to device-2 --full

⚠️  CRITICAL OPERATION: Full Device Teleport

Source device: device-1 (primary)
Target device: device-2 (blank)

State size: 127 GB
Entities: 14 RDA + 23 MDA + 1 ARE
Actions in flight: 2 (will freeze)

Estimated time: 45 minutes
Authority required: T4+ Governance

? Confirm full teleport [y/N]: y
? Enter governance approval code: [hidden]

Starting full teleport...

Phase 1: Snapshot (45 min)
  ├─ Freezing all MDA... DONE (2s)
  ├─ Snapshot RDA states... DONE (5s)
  ├─ Snapshot ARE kernel... DONE (3s)
  ├─ Compress file system... WORKING (23/45 min)
  
[Continue streaming...]

✓ Full teleport complete (45m 23s)
✓ Device-1 sealed (cryptographic)
✓ Device-2 active (all systems)
✓ Ledger: TELEPORT-COMPLETE (1 entry)

Verification:
  ├─ Master hash: MATCH
  ├─ File count: 47,291 files
  ├─ Entities: All present
  ├─ Ledger: Portable
  └─ Status: READY FOR PRODUCTION
```

---

## 5. Pre-flight Check (`hacer tp:pre`)

Validate readiness before any teleport.

### `hace teleport:pre <teleport_type> --source <dev> --dest <dev> [--detailed]`

**Types:** fn | co | ex | re

**Checks:**
```
Network:
  - Connectivity (ping)
  - Bandwidth (test transfer)
  - Encryption (key exchange)

Source:
  - Entity existence
  - FEH validity
  - Locks/conflicts
  - Resource usage

Destination:
  - ARE running
  - Disk space
  - Network ready
  - Authority valid
  - Version compat
  
Ledger:
  - Poly Ledger accessible
  - Write permission
  - Timestamp sync
```

**Example:**
```bash
$ hace teleport:pre fn mod-aar-payment --source device-1 --dest device-2

✓ Pre-flight checks for Function Teleport

Network: ✓ OK
  ├─ device-1 → device-2: CONNECTED
  ├─ Latency: 15ms
  ├─ Bandwidth: 125 Mbps
  └─ Encryption: TLS 1.3

Source: ✓ OK
  ├─ mod-aar-payment: EXISTS
  ├─ FEH: 0xA1B2C3... (valid)
  ├─ Locks: none
  └─ Size: 2.3 MB

Destination: ✓ OK
  ├─ ARE: RUNNING (v1.3.0)
  ├─ Disk free: 45 GB
  ├─ Network: READY
  ├─ Authority: VALID (T3)
  └─ Version compat: YES

Ledger: ✓ OK
  ├─ Poly Ledger: ACCESSIBLE
  ├─ Permission: WRITE_OK
  └─ Sync: 0ms drift

✅ PRE-FLIGHT PASSED - Ready to teleport
```

---

## Safety Guarantees

### Atomicity

```
Teleport = Atomic unit
Success = Full completion + Ledger entry
Failure = Rollback (source unchanged) + Ledger FAILED entry
No partial states.
```

### Determinism

```
Source state = Destination state (byte-for-byte)
Verified via: FEH hash
No divergence: USE ONLY Teleported State
```

### Ordering

```
Ledger records:
  1. TELEPORT_START
  2. TELEPORT_SEND (step progress)
  3. TELEPORT_VERIFY (destination)
  4. TELEPORT_COMPLETE (atomic)

Provides: Total ordering across devices
```

### Authority Protection

```
Contract teleport = authority flows to destination
NOT: Unilateral grant
MUST: Destination device proves readiness
LEDGER: Records every authority transfer
```

---

## Teleport Shortcuts

For convenience:

```bash
# Instead of:
hace teleport:fn <fap> --to <dev>
# Can use:
hace tp:fn <fap> --to <dev>

# Instead of:
hace teleport:contract <id> --to <dev>
# Can use:
hace tp:co <id> --to <dev>
```

---

## Failure Modes & Recovery

### Network Failure During Transport

```
Detection: Checksum mismatch
Action: Auto-retry (exponential backoff, 5 attempts)
Fallback: Rollback to source
Ledger: TELEPORT_FAILED entry (with error code)
Recovery: Manual retry or investigate
```

### Destination Corruption

```
Detection: FEH mismatch at destination
Action: DO NOT activate
Ledger: TELEPORT_VERIFY_FAILED entry
Recovery: Wipe destination, retry OR investigate
```

### k.mother Mismatch (Critical)

```
Detection: k.mother version incompatible
Action: Reject teleport
Ledger: TELEPORT_KERNEL_MISMATCH entry
Recovery: Upgrade destination ARE first
```

---

## Development Notes

- [ ] Network transport protocol (TLS + checksum)
- [ ] State snapshot serialization
- [ ] Atomic commit mechanism
- [ ] Ledger integration for all steps
- [ ] Encryption key management
- [ ] Parallel transport (multiple chunks)
- [ ] Resume on network recovery
- [ ] Verification algorithms (FEH, hash)
- [ ] Pre-flight validation suite
- [ ] Device registry integration
