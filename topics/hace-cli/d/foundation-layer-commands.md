# Foundation Layer Commands (FEM/NEP/CEP)

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CSA, CRD, T3C  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know\topics\hace-cli\d\foundation-layer-commands.md`  
> **Related:** ASOD v1.3.0 RDA Lifecycle, ARE Core

---

## Overview

Foundation Layer commands manage **Function Engines (FEM)**, **Nano Engine Parts (NEP)**, and **Crystallized Engine Products (CEP)** - the core artifacts of ASOD.

### The Engine Lifecycle

```
FEM (Foundation)  →  NEP (Assembly)  →  CEP (Crystallized)
  ↓                     ↓                    ↓
Blueprint          Components built     Logic frozen
Design sealed      Semi-finished         Ledger locked
Immutable         Testable              Deployable
```

---

## 1. FEM Commands (Foundation Engine Management)

### `hace fem:me <name> [--scope <scope>] [--ascs <n>]`

Initialize **Mother Engine** - the root FEM for a system.

**Authority:** T4 (Governance - CEO approval)

**Scope options:**
- `core` - Core systems (ARE, k.mother)
- `domain` - Domain-specific engine
- `app` - Application engine

**Parameters:**
```
name                 Engine name (e.g., "system-auth", "payment-core")
--scope <scope>      core | domain | app
--ascs <n>          Required ASC weight (0.0-1.0, default 0.65)
--policy <file>     Governance policy file
--resources <spec>   Min/max resources needed
```

**Process:**
```
1. Verify requester is T4
2. Check ASC weight >= threshold
3. Generate unique engine ID
4. Create FEM structure
5. Initialize empty CEP list
6. Register in Poly Ledger (MOTHER_ENGINE entry)
7. Return FEM root reference
```

**Example:**
```bash
$ hace fem:me payment-system --scope domain --ascs 0.75

⚠️  CRITICAL: Creating Mother Engine

Engine:     payment-system
Scope:      Domain (payment processing)
Min ASC:    0.75
Authority:  CEO verification required

Enter CEO approval: [hidden]

✓ Mother Engine created: FEM-PAYMENT-SYSTEM
✓ Engine ID: 9f3a0e8d2b1c4765e6d9a2f8b3c1e7d0
✓ Registered in Poly Ledger: LE-2026-K1L2
✓ Ready for component development
```

---

### `hace fem:new <name> [--parent <fap>] [--boundary <mode>] [--scale <size>]`

Create new FEM (derived from parent or root).

**Parameters:**
```
name                 Engine name
--parent <fap>       Parent FEM (optional, defaults to root)
--boundary <mode>    core | edge | contained
--scale <size>       micro | mini | mega
--description <text> Engine description
```

**Boundary modes:**
- **core:** System-critical (CSA/CRD approval, no external deps)
- **edge:** Standard (L2+, plugin.aa allowed)
- **contained:** User-space (L1+, syntax checks only)

**Scale profiles:**
```
micro:    Single function, <100KB
mini:     Small engine, <1MB
mega:     Complex engine, >1MB
```

**Authority:** T1+ (Developer)

**Example:**
```bash
$ hace fem:new payment-escrow --parent payment-system --boundary edge --scale mini

Creating Engine:
  Name: payment-escrow
  Parent: payment-system
  Boundary: Edge
  Scale: Mini (<1MB)

✓ FEM created: FEM-PAYMENT-ESCROW
✓ Parent link: FEM-PAYMENT-SYSTEM → FEM-PAYMENT-ESCROW
✓ Ready for NEP development
```

---

### `hace fem:list [--scope <scope>] [--search <pattern>]`

List all FEM in system.

```bash
$ hace fem:list --scope domain

Domain FEMs:
┌─────────────────────┬───────┬────────┬──────────┐
│ Name               │ Owner │ Status │ NEP Cnt  │
├─────────────────────┼───────┼────────┼──────────┤
│ payment-system     │ AA    │ ALIVE  │ 8        │
│ identity-core      │ AA    │ ALIVE  │ 12       │
│ commerce-hub       │ AA    │ ALIVE  │ 5        │
│ governance-engine  │ AA    │ ALIVE  │ 3        │
└─────────────────────┴───────┴────────┴──────────┘
```

---

### `hace fem:map [--engine <fap>] [--depth <n>] [--visualize]`

Show FEM dependency map.

```
payment-system (FEM-ROOT)
├─ payment-escrow (NEP-1, NEP-2) → CEP-ESCROW-LIVE
├─ payment-processor (NEP-3, NEP-4) → CEP-PROCESSOR-LIVE
├─ payment-validation (NEP-5) → CEP-VALIDATION-LIVE
└─ payment-dispute (NEP-6, NEP-7) → CEP-DISPUTE-STAGING
```

---

### `hace fem:remove <fap> [--force] [--archive]`

Remove FEM (must have no active NEP).

**Authority:** T2+ (owner or admin)

**Destructive operation!**

```bash
$ hace fem:remove FEM-OLD-SYSTEM --archive

⚠️  Removing FEM

Engine: FEM-OLD-SYSTEM
Status: ORPHANED (0 NEP)
Archive: YES (backup created)

? Confirm removal [y/N]: y

✓ Archived to Storage MDA
✓ Removed from ARE registry
✓ Ledger: FEM_REMOVED entry
```

---

## 2. NEP Commands (Nano Engine Parts)

### `hace nep:create <name> [--engine <fap>] [--language <lang>] [--template <type>]`

Create new NEP (source component).

**Parameters:**
```
name                 Component name
--engine <fap>       Parent FEM (required)
--language <lang>    rust | go | python | wasm | typescript
--template <type>    auth | payment | storage | network | compute
--vibe <style>       Design template/vibe
```

**Authority:** T1+ (Developer)

**Templates:**
- `auth` - Authentication/authorization module
- `payment` - Financial transaction
- `storage` - Data persistence
- `network` - Communication/networking
- `compute` - Heavy computation

**Example:**
```bash
$ hace nep:create escrow-logic --engine payment-system --language rust --template payment --vibe financial-grade

Creating NEP:
  Name: escrow-logic
  Parent: payment-system
  Language: Rust
  Template: Payment (Vibe: financial-grade)

✓ NEP scaffold created
✓ Generated: src/lib.rs, tests/, Cargo.toml
✓ Vibe constraints: financial-grade applied
✓ Ready for development in ha://nep/

Developer task:
  - Implement escrow-logic in ha://nep/escrow-logic/
  - Follow vibe constraints (financial-grade)
  - Run hace nep:test
  - Then hace nep:seal when ready
```

---

### `hace nep:list [--engine <fap>] [--status <status>]`

List NEP in engine.

**Status:** dev | testing | ready | sealed

---

### `hace nep:test <nep_id> [--coverage] [--deep] [--integration]`

Run tests on NEP.

**Test levels:**
- `unit` - No dependencies
- `integration` - With parent/sibling NEP
- `deep` - Full scenario testing

**Authority:** T1+ (Developer or owner)

```bash
$ hace nep:test NEP-ESCROW-LOGIC --deep

Testing: NEP-ESCROW-LOGIC
Language: Rust

┌────────────────────────────┐
│ Unit Tests                 │
├────────────────────────────┤
│ ✓ test_escrow_create       │
│ ✓ test_escrow_lock         │
│ ✓ test_escrow_release      │
│ ✓ test_escrow_dispute      │
│ - test_edge_cases (12 sub) │
└────────────────────────────┘

Coverage: 94.7% (target: 90%)
Status: ✓ PASS

Running deep tests...
  Scenario 1: Normal flow (3.2s) ✓
  Scenario 2: Dispute flow (5.1s) ✓
  Scenario 3: Timeout handling (2.8s) ✓
  Scenario 4: Multi-party (7.4s) ✓

✓ All tests passed
Ready for sealing.
```

---

### `hace nep:link <nep_id> <dependency> [--version <ver>]`

Link NEP to dependency.

**Dependencies:** Other NEP, external CEP, library

```bash
$ hace nep:link NEP-ESCROW-LOGIC mod-aar-crypto --version "^1.2.0"

✓ Linked: NEP-ESCROW-LOGIC → mod-aar-crypto v1.2.0
✓ Vibe constraints: Verified compatible
✓ Resource estimate: $0.05 per ARAction
```

---

### `hace nep:seal <nep_id> [--confirm] [--memo <text>]`

Convert NEP → CEP (crystallize).

**Authority:** T2+ (owner or T3 admin)

**Immutable transformation:**

```
NEP (mutable source) → CEP (frozen artifact)
  - Compile/package
  - Compute FEH hash
  - Sign with developer key
  - Register FEH in Poly Ledger
  - Lock against mutation
```

**Example:**
```bash
$ hace nep:seal NEP-ESCROW-LOGIC --memo "v1.0 stable release"

Crystallizing NEP:
  Source: NEP-ESCROW-LOGIC
  Language: Rust
  Tests: PASSED (94.7% coverage)
  Dependencies: 3 resolved
  Estimated size: 245 KB

Compilation: Compiling... DONE (2.3s)
  ├─ Binary: 156 KB
  ├─ Assets: 0 KB
  └─ Metadata: 89 KB

FEH Computation:
  SHA3-256: COMPUTING...
  Result: 0xA1B2C3D4E5F6...

? Confirm crystallization [y/N]: y
Confirm again (irreversible) [y/N]: y

✓ CEP created: CEP-ESCROW-LOGIC-V1
✓ FEH: 0xA1B2C3D4E5F6...
✓ Registered: Poly Ledger LE-2026-M3N4
✓ Status: FROZEN (cannot be mutated)
✓ Ready for deployment (hace cep:publish)
```

---

## 3. CEP Commands (Crystallized Engine Products)

### `hace cep:seal <nep_id> [--force] [--memo <text>]`

**Alias for `hace nep:seal`** (can be called from either direction).

---

### `hace cep:publish <cep_id> [--realm <realm>] [--visibility <vis>] [--certification <level>]`

Publish CEP to Helio milky way.

**Realms:**
- `ho://milky/` - Public marketplace
- `ho://gov/` - Government-only
- `ho://private/` - Private/vendororganization
- `ha://local/` - Local-only

**Visibility:**
- `public` - Anyone can discover
- `unlisted` - Direct link only
- `private` - Whitelist only

**Certification:**
- `none` - No certification
- `vendor` - Vendor self-certified
- `authority` - Authority-certified
- `royal` - Royal-tier certification

**Authority:** T3+ (with certification authority if needed)

**Example:**
```bash
$ hace cep:publish CEP-ESCROW-LOGIC-V1 --realm ho://milky/ --visibility public --certification royal

Publishing CEP:
  ID: CEP-ESCROW-LOGIC-V1
  FEH: 0xA1B2C3D4E5F6...
  Size: 245 KB
  Realm: ho://milky/ (public marketplace)
  Visibility: public
  Certification: Royal (requires approval)

Uploading to Helio...
  Progress: ├████████████████░░░░ 85%

Royal certification request...
  Authority: CSA + CRD approval required
  Status: PENDING

? Confirm upload [y/N]: y

✓ Uploaded to Helio
✓ FEH registered in Poly Ledger
✓ Public URL: ho://milky/vendor/aa/escrow-logic/v1.0.0
✓ Waiting for certification...

Notification: Certification approved (5 min later)
✓ Now available publicly
```

---

### `hace cep:verify <cep_id> [--ledger-check] [--bytecode-check]`

Verify CEP integrity.

**Checks:**
- FEH computation
- Ledger registration
- Bytecode checksum
- Signature validity

---

### `hace cep:revoke <cep_id> [--reason <text>] [--replacement <cep_new>]`

Revoke published CEP (governance operation).

**Authority:** T4+ (Governance)

**Scenarios:**
- Security vulnerability discovered
- Licensing violation
- No longer maintained
- Replaced by newer version

**Process:**
```
1. Mark as REVOKED in Poly Ledger
2. Prevent future dyload attempts
3. Notify all active consumers
4. Provide rollback instructions (if replacement provided)
5. Archive for forensic analysis
```

**Example:**
```bash
$ hace cep:revoke CEP-ESCROW-LOGIC-V1 \
  --reason "Security: Integer overflow in amount calculation" \
  --replacement CEP-ESCROW-LOGIC-V2

⚠️  CRITICAL: Revoking CEP

CEP: CEP-ESCROW-LOGIC-V1
FEH: 0xA1B2C3D4E5F6...
Reason: Security vulnerability
Replacement: CEP-ESCROW-LOGIC-V2

Active instances: 47 RDA using this CEP

? Confirm revocation [y/N]: y
? Final confirmation [y/N]: y

✓ CEP revoked: Marked in Poly Ledger
✓ Notifications sent to 47 consumers
✓ Dyload blocked
✓ Migration guide available
✓ Ledger: CEP_REVOKED entry (immutable)
```

---

## 4. BLUEPRINT Commands

### `hace blueprint:audit <engine_id> [--deep] [--csa-approval]`

Audit engine blueprint before crystallization.

**Checks:**
- vibe constraints met
- dependencies resolved
- RC Frame compliance
- Authority boundaries respected
- Resource estimates accurate

**Authority:** T2+ (owner), T3+ (deep audit)

```bash
$ hace blueprint:audit FEM-PAYMENT-SYSTEM --deep --csa-approval

Auditing Blueprint:
  Engine: FEM-PAYMENT-SYSTEM
  NEP count: 8
  Total size: 1.8 MB

Vibe Compliance: ✓ financial-grade
├─ No external untrusted APIs: ✓
├─ Encryption enforced: ✓
├─ Audit logging present: ✓
└─ State machine determinism: ✓

Dependencies: ✓ Resolved
├─ mod-aar-crypto v1.2.0: ✓
├─ mod-aar-ledger v2.1.0: ✓
└─ mod-aar-identity v1.5.2: ✓

RC Frame: ✓ Compliant (#RC-FEM-PAYMENT)

Authority: ✓ Valid
├─ Owner: AA MNC: ✓
├─ Required ASC: 0.75: ✓
└─ Governance approval: PENDING

CSA Deep Review: Requesting...
  CSA reviewing (this may take 30-60 minutes)
  CSA feedback: "Excellent security posture. Ready for production."

✓ Blueprint audit passed
Ready for crystallization phase
```

---

### `hace blueprint:compile <engine_id> [--format <fmt>]`

Compile engine blueprint to specification document.

**Formats:**
- `ailand` - AIL documentation
- `markdown` - Markdown doc
- `spec` - Formal specification
- `diagram` - ASCII diagrams

---

## Permission Matrix

| Command | Min Tier | Confirmation | Ledger |
|---------|----------|--------------|--------|
| fem:me | T4 | YES | YES |
| fem:new | T1 | - | YES |
| fem:remove | T2 | YES | YES |
| nep:create | T1 | - | NO (until seal) |
| nep:seal/cep:seal | T2 | YES | YES |
| cep:publish | T3 | - | YES |
| cep:revoke | T4 | YES | YES |
| blueprint:audit | T2 | - | NO |

---

## Integration with ASOD v1.3.0

All commands integrate with:

1. **k.mother:** Verifies authority before mutations
2. **Poly Ledger:** Records all FEH/CEP operations
3. **ARE:** Execution substrate for testing
4. **Helio:** Publishing destination
5. **DIM:** Context (jurisdiction, scope) constraints

---

## Development Notes

- [ ] FEM/NEP/CEP creation workflow
- [ ] Vibe constraint enforcement
- [ ] FEH computation engine
- [ ] Ledger integration
- [ ] Multi-language compilation support
- [ ] Dependency resolution
- [ ] Test harness
- [ ] Blueprint audit engine
- [ ] Publishing orchestration
- [ ] Revocation & rollback procedures
