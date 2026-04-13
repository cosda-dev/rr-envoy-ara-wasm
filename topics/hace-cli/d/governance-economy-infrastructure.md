# Governance, Economy & Infrastructure Commands

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CSA, CTO  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d/governance-economy-infrastructure.md`  
> **Related:** ASOD v1.3.0 Governance Layer

---

## Overview

Commands for governance enforcement, economic management, resource control, and infrastructure operations.

### Command Groups

```
gov:*            (Governance enforcement)
eco:*            (Economic/ledger operations)
res:*            (Resource management)
dim:*            (Dimensional context)
franchise:*      (Franchise contracts)
dyload:*         (Dynamic loading)
```

---

## 1. GOV Commands (Governance)

### `hace gov:enforce <rule> [--scope <scope>] [--retroactive]`

Enforce a governance rule.

**Parameters:**
```
rule                Rule identifier or definition
--scope <scope>     affected | all | specific-devices
--retroactive       Apply to past actions (T5 only)
--verify             Verification step
```

**Examples:**
```bash
# Enforce security rule
$ hace gov:enforce "no-untrusted-contract" --scope all

# Enforce payment rule
$ hace gov:enforce "max-transaction-100000-usd" --scope affected

# Enforce DIM policy
$ hace gov:enforce "location-within-jurisdiction" --scope specific-devices --list-devices

# Retroactively enforce (dangerous)
$ hace gov:enforce "banned-actor:xyz" --retroactive --scope all
⚠️  This will revoke: 47 tickets, 3 active sessions, 12 franchises
```

---

### `hace gov:override <verdict_id> [--reason <text>] [--authority <key>]`

Override a k.mother verdict (CEO/T5 only).

**Authority:** T5 (Sovereign - requires HI-Key)

**Safety:**
```
1. Requires CEO authentication (HI-Key no less)
2. Reason must be provided
3. Double confirmation required
4. Immutable ledger entry
5. Notification to CSA + audit team
6. No way to hide/revoke override
```

**Example:**
```bash
$ hace gov:override VRD-2026-12345 --reason "Emergency security exception"
Enter HI-Key: [hidden]

⚠️  CRITICAL OPERATION: Override k.mother Verdict

Verdict ID: VRD-2026-12345
Original: DENIED (Unauthorized access to System MDA)
Override: APPROVED (Executive decision)
Reason: Emergency security exception

Immutable ledger entry will be created.
Audit team notified automatically.

? Confirm override [y/N]: y
? Final confirmation [y/N]: y

✓ Verdict override recorded
✓ Ledger: OVERRIDE-2026-E5F6 (immutable)
✓ Notifications sent
✓ Action proceeded
```

---

### `hace gov:escalate <issue_id> [--priority <level>] [--assign <actor>]`

Escalate governance issue.

**Escalation path:**
```
L1: Device admin
L2: Zone admin
L3: Governance council
L4: CEO/Authority board
L5: Constitutional review
```

---

### `hace gov:vote <proposal_id> [--choice <yes|no|abstain>]`

Vote on a governance proposal.

**Types:**
- Policy amendments
- Authority framework changes
- Budget allocations
- Constitution modifications

---

### `hace gov:asc <command> [<actor>] [--level <n>]`

Manage Authority Standing Certificate (ASC).

```bash
# Check ASC weight
hace gov:asc check --actor user@example.com
ASC Weight: 0.85/1.0 (high standing)

# Adjust ASC (for policy/badBehavior)
hace gov:asc adjust --actor badger@example.com --level 0.2
⚠️  ASC downgraded (0.85 → 0.20)

# Restore ASC
hace gov:asc restore --actor reformed@example.com
✓ ASC restored to baseline
```

---

## 2. ECO Commands (Economy)

### `hace eco:price <item> [--currency <code>]`

Show pricing for operation/resource.

**Items:**
- CEP storage (per MB/year)
- ArAction execution (per step)
- MDA spawning (per instance)
- Computation (per CPU-second)
- Bandwidth (per GB)
- Ledger writes (per entry)

**Example:**
```bash
$ hace eco:price CEP-storage --currency USD

CEP Storage Pricing:
┌──────────────────────────────────┐
│ Size     │ Annual Cost (USD) │ Per GB │
├──────────┼──────────────────┼────────┤
│ 1 MB     │ $0.01            │ $10.24 │
│ 100 MB   │ $0.72            │ $7.32  │
│ 1 GB     │ $7.20            │ $7.20  │
│ 10 GB    │ $57.60           │ $5.76  │
│ 100 GB   │ $460.80          │ $4.61  │
└──────────┴──────────────────┴────────┘

Volume discounts available.
Non-profit: 50% discount.
```

---

### `hace eco:ledger [--since <time>] [--actor <id>] [--balance]`

View economic ledger (Poly Ledger subset).

**Shows:**
- Transactions
- Balances
- Credits/debits
- Pricing changes
- Economic events

---

### `hace eco:stake <amount> [--currency <code>] [--lock-duration <days>]`

Stake capital for various purposes.

**Use cases:**
- Security deposit (franchise)
- Economic collateral
- Voting weight
- Slashing risk

**Example:**
```bash
$ hace eco:stake 1000 --currency USD --lock-duration 365

Staking $1,000 USD for 1 year

Benefits:
  ├─ Voting power: +0.5 (proportional)
  ├─ Yield: ~5% annually = $50
  ├─ Collateral available
  └─ Tax benefits (jurisdiction-dependent)

? Confirm stake [y/N]: y
✓ Staked: $1,000 USD
✓ Lock-up until: 2027-03-19
✓ Ledger entry: STK-2026-F7G8
```

---

### `hace eco:reward <actor> <amount> [--currency <code>] [--reason <text>]`

Distribute reward (governance/T3+).

**Authority:** T3+ (Domain admin)

**Reasons:**
- Contribution reward
- Bounty payout
- Referral commission
- Community incentive

---

### `hace eco:fee <operation> [--estimate]`

Show or estimate fee for operation.

```bash
$ hace eco:fee "ar:submit CEP-intensive" --estimate

Fee Estimate:
  Base fee: $0.05
  Complexity multiplier: 2.3x
  Network multiplier: 1.1x
  Total estimate: $0.13

Actual fee may vary based on:
  - Network congestion
  - Execution complexity
  - Resource usage
```

---

## 3. RES Commands (Resource Management)

### `hace res:pool [--verbose]`

Show all resource pools.

**Pools:**
- CPU (cores)
- Memory (MB)
- Storage (GB)
- Bandwidth (Mbps)
- Energy (W)
- GPU (units)

---

### `hace res:status [--detailed]`

Current resource utilization.

```bash
$ hace res:status --detailed

┌─────────────────────────────────┐
│ Resource Status                 │
├──────────┬───────┬────┬─────────┤
│ Pool     │ Used  │Cap │ Pressure│
├──────────┼───────┼────┼─────────┤
│ CPU      │ 6/8   │75% │ NORMAL  │
│ Memory   │ 3/8GB │38% │ NORMAL  │
│ Storage  │ 45/64 │70% │ MEDIUM  │
│ Bandwidth│482/500│96% │ HIGH    │
│ Energy   │ 45/60 │75% │ NORMAL  │
└──────────┴───────┴────┴─────────┘

Bandwidth is constrained - may affect:
  - Large CEP downloads
  - Real-time MDA communication
  - Video streaming RDAs
```

---

### `hace res:quota <actor> [--resource <type>] [--set <value>]`

View or set resource quota for actor.

**Authority:** T3+ (System admin)

```bash
# View quota
$ hace res:quota user@example.com
  CPU: 2 cores
  Memory: 2 GB
  Storage: 100 GB (used: 45 GB)
  Bandwidth: 50 Mbps

# Set quota
$ hace res:quota user@example.com --resource CPU --set 4
✓ CPU quota updated: 2 → 4 cores
```

---

### `hace res:pressure [--metric <metric>]`

System pressure metrics.

**Metrics:**
- CPU pressure (0-100%)
- Memory pressure
- Storage pressure
- Network pressure
- Thermal pressure (device temp)

**Actions triggered by high pressure:**
- Throttle background processes
- Pause non-essential MDA
- Trigger garbage collection
- Alert admins
- Request resource migration

---

### `hace res:limit <resource> <value> [--soft|--hard]`

Set resource limits.

**Soft limit:** Warning but continues  
**Hard limit:** Rejects/stops operation

---

## 4. DIM Commands (Dimensional Context)

### `hace dim:inspect <dim_id> [--full]`

Inspect a DIM (Dimensional Intrinsic Metadata).

**DIM components:**
- Core (value, type)
- Overlay (context, space, time, social)
- Trust proof

**Authority:** Usually visible (public DIM)

```bash
$ hace dim:inspect DIM-LOC-NYC

┌─────────────────────────────────┐
│ DIM Inspection                  │
├─────────────────────────────────┤
│ ID:        DIM-LOC-NYC         │
│ Type:      Location            │
│ Value:     40.7128°N 74.0060°W │
│                                 │
│ Overlay:                        │
│  Space:    New York City        │
│  Time:     2026-03-19 14:32:15 │
│  Social:   Public (trust: 0.95) │
│                                 │
│ Proof:     ZE-2026-H1J2...     │
│ Updated:   1 hour ago          │
└─────────────────────────────────┘
```

---

### `hace dim:verify <dim_id> [--sig <signature>]`

Verify DIM integrity.

**Checks:**
- Signature valid
- Hash matches
- Timestamp within range
- Trust proof valid

---

### `hace dim:bind <dim_id> <entity_id> [--scope <scope>]`

Bind DIM to entity.

**Use cases:**
- Locate user (with permission)
- Context-aware execution
- Jurisdiction verification
- Policy enforcement

**Authority:** Entity owner or T3+ admin

---

### `hace dim:policy <policy_name> [--verify <dim>]`

Check if DIM satisfies policy.

```bash
$ hace dim:policy "must_be_within_EMEA" --verify DIM-LOC-NYC

Policy: must_be_within_EMEA
DIM location: 40.7128°N 74.0060°W (New York City, USA)

Result: ❌ POLICY VIOLATED
  Expected region: Europe, Middle East, Africa
  Actual region: North America
```

---

## 5. FRANCHISE Commands (Franchise Contracts)

### `hace franchise:grant <fap> --to <actor> [--terms <file>] [--territory <zone>]`

Grant franchise license.

**Authority:** T4+ (Governance)

**Terms file contains:**
- Revenue sharing (%)
- Territory rights
- Exclusivity
- Support obligations
- Term length
- Termination conditions

**Example:**
```bash
$ hace franchise:grant mod-aar-payment --to company-xyz --terms franchise-terms.ail

Granting franchise:
  App: mod-aar-payment
  Franchisee: company-xyz
  Territory: Worldwide (with restrictions)
  Duration: 3 years
  Revenue share: 30% to franchisor
  
? Confirm franchise [y/N]: y
✓ Franchise contract created: FRN-2026-I3K4
✓ Registered in Poly Ledger
✓ Both parties notified
```

---

### `hace franchise:revoke <contract_id> [--reason <text>] [--buyout <amount>]`

Revoke franchise (must follow contract terms).

**Authority:** T4+ or contract owner

---

### `hace franchise:list [--owner <actor>] [--franchise-holder <actor>]`

List all franchises.

```bash
$ hace franchise:list --owner company-xyz

Franchises granted by company-xyz:
┌────────────────┬──────────┬──────────┬────────┐
│ FRN ID        │ App      │ Holder   │ Status │
├────────────────┼──────────┼──────────┼────────┤
│ FRN-2025-A001 │ App-1    │ company-a│ ACTIVE │
│ FRN-2025-A002 │ App-2    │ company-b│ EXPIRED│
│ FRN-2026-A003 │ App-3    │ company-c│ ACTIVE │
└────────────────┴──────────┴──────────┴────────┘
```

---

### `hace franchise:audit <contract_id> [--detailed]`

Audit franchise compliance.

**Checks:**
- Revenue reporting accurate
- Territory compliance (if exclusive)
- Support obligations met
- Quality standards maintained
- Ledger consistency

---

## 6. DYLOAD Commands (Dynamic Loading)

### `hace dyload <fap> [--from <source>] [--cache] [--verify]`

Dynamically load CEP at runtime.

**Sources:**
- Local cache (ha://rew/)
- Helio (ho://milky/)
- Network share
- Device peer

**Process:**
```
1. Resolve FAP → FEH
2. Check local cache
3. If not cached: download from source
4. Verify FEH matches ledger
5. Load into ARE runtime
6. Register with dyloader
7. Make available to RDA/MDA
```

**Example:**
```bash
$ hace dyload mod-aar-finance --from ho://milky/vendor/aar --verify

Resolving: mod-aar-finance
  Latest: v2.1.0
  FEH: 0xF9E8D7C6...

Checking cache... NOT FOUND (0.2s)
Downloading from Helio Milky... (2.3s)
  ├─ mod-aar-finance.cep (2.1 MB)
  └─ Verifying FEH... ✓ MATCH

Loading into ARE... DONE (0.8s)
  ├─ Registered with dyloader
  ├─ Available for: RDA (finance-app, accounting)
  ├─ Available for: MDA (Finance_MDA)
  └─ Expiry: Never (cached)

✓ Ready to use
```

---

### `hace dyload:cache [--list] [--stats] [--clear <older-than>]`

Manage dyloader cache.

```bash
$ hace dyload:cache --stats

Cache statistics:
  Total size: 12.3 GB
  Items: 147 CEPs
  Oldest: 90 days
  Newest: 1 hour

Cleanup recommendations:
  Items unused >60d: 23 items (3.2 GB)
  Suggest: hacer dyload:cache --clear "60 days ago"
```

---

## Development Notes

- [ ] Governance rule engine
- [ ] Economic ledger (subset of Poly Ledger)
- [ ] Resource quota enforcement
- [ ] DIM verification & binding
- [ ] Franchise contract management
- [ ] Dyloader cache strategies
- [ ] Policy violation detection
- [ ] Authority override logging
- [ ] Integration with k.mother v1.3.0
