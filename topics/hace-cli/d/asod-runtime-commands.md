# ASOD Runtime & Orchestration Commands

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CSA, CTO  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d/asod-runtime-commands.md`  
> **Related:** ASOD v1.3.0 Architecture Handover

---

## Overview

Commands for ARE runtime control, orchestration, flow management, and authority enforcement. These are the **operational commands** that directly interface with ASOD v1.3.0 kernel.

### Command Groups

```
ar:*         (ArAction Control)
orch:*       (Orchestration)
dage:*       (Flow & State Graph)
rcoe:*       (Authority Engine)
dev:*        (DevScope - Development)
```

---

## 1. AR Commands (ArAction Control)

### `hace ar:submit <action> [--priority <level>] [--timeout <sec>]`

Submit an ArAction (Authority Reaction Action) to the kernel.

**Parameters:**
```
action              ArAction specification (JSON/AIL)
--priority <level>  normal | high | critical (default: normal)
--timeout <sec>     Execution timeout (default: 300)
--dry-run           Test without executing
--ticket <id>       Use existing AccessTicket
```

**Output:**
```yaml
action_submission:
  action_id: uuid
  status: QUEUED | EXECUTING | COMPLETED | FAILED
  kernel_verdict: APPROVED | DENIED | PENDING
  ledger_hash: "0xLED..."
  timestamp: int64
```

**Example:**
```bash
$ hace ar:submit '{
    "intent": "Transfer funds",
    "actor": "user@example.com",
    "target": "payment-contract",
    "params": {"amount": 1000, "currency": "USD"}
  }' --priority high

✓ ArAction submitted: ACT-2026-A1B2
✓ Kernel verdict: APPROVED
✓ Executing in ARE...
```

---

### `hace ar:status [<action_id>] [--verbose] [--watch]`

Check status of ArAction(s).

**Flags:**
- `--verbose`: Full details including internal state
- `--watch`: Stream updates (tail-like)

**Example:**
```bash
$ hace ar:status ACT-2026-A1B2 --verbose

┌─────────────────────────────────────┐
│ ArAction Status                     │
├─────────────────────────────────────┤
│ ID:             ACT-2026-A1B2       │
│ Status:         EXECUTING           │
│ Priority:       HIGH                │
│ Kernel Verdict: APPROVED            │
│ Elapsed:        2.3s / 300s timeout │
│                                      │
│ k.mother Gate:  PASSED (step 5/14)  │
│ ExecutionCtx:   Bound to Ticket-123 │
│ Resource State: Within quota        │
│                                      │
│ Pre-state Hash: 0xPRE...            │
│ Expected Post:  0xPOST...           │
└─────────────────────────────────────┘

Next step: Reconciliation (step 13)
```

---

### `hace ar:cancel <action_id> [--force]`

Cancel a pending or executing ArAction.

**Authority:** T2+ (or action owner)

**Example:**
```bash
$ hace ar:cancel ACT-2026-A1B2 --force

⚠️  Action Cancellation
   ID: ACT-2026-A1B2
   Status: EXECUTING (step 8/14)
   Force: YES

? Confirm cancellation [y/N]: y

✓ Action cancelled
✓ Rollback initiated (1.2s)
✓ Resources released
✓ Ledger entry: CANCELLED
```

---

### `hace ar:inspect <action_id> [--step <n>] [--machine]`

Detailed inspection of ArAction execution.

**Options:**
```
--step <n>      Show specific step (1-14)
--machine       JSON output for tooling
--timeline      ASCII timeline
```

**14-Step Pipeline:**
1. Submit
2. Flow Validation (DAGE)
3. Constitutional Filter
4. Authority Gate (RCOE)
5. DIM Policy Check
6. Resource Feasibility
7. Priority Arbitration
8. ExecutionContext Bind
9. AtomEngine.before_execute
10. State Access Gate
11. AtomEngine.execute
12. Reconcile
13. Ticket Consume
14. Resource Release

---

### `hace ar:replay <action_id> [--from-step <n>] [--simulate]`

Replay an action from start or specific step.

**Authority:** T3+ (requires audit)

**Example:**
```bash
$ hace ar:replay ACT-2026-A1B2 --from-step 11 --simulate

✓ Preparing replay...
✓ State snapshot loaded from step 10
✓ Executing step 11: AtomEngine.execute (simulated)
✓ Step 12: Reconcile (simulated)
...
✓ Replay complete
✓ Result matches original: YES
✓ No side effects (simulated)
```

---

### `hace ar:history [--actor <id>] [--limit <n>] [--since <time>]`

View action execution history.

**Example:**
```bash
$ hace ar:history --since "2h ago" --limit 20

┌────────┬──────────────────────┬────────┬─────────┐
│ Time   │ Action ID            │ Status │ Verdict │
├────────┼──────────────────────┼────────┼─────────┤
│ 14:32  │ ACT-2026-Q9Z8       │ ✓      │ OK      │
│ 14:15  │ ACT-2026-P7Y6       │ ✓      │ OK      │
│ 14:02  │ ACT-2026-O5X4       │ ✗      │ DENIED  │
│ 13:47  │ ACT-2026-N3W2       │ ✓      │ OK      │
...
└────────┴──────────────────────┴────────┴─────────┘

Total: 47 actions (last 7 days)
Success rate: 97.9%
```

---

## 2. ORCH Commands (Orchestration)

### `hace orch:status [--verbose]`

Orchestrator overall status.

**Includes:**
- Queue depth
- Priority distribution
- Resource utilization
- MDA allocation
- Performance metrics

---

### `hace orch:queue [--filter <state>] [--sort <field>]`

View action queue.

**Filter options:** PENDING | EXECUTING | SCHEDULED

**Sort options:** priority | arrival_time | resource_need

---

### `hace orch:flush [--dry-run] [--timeout <sec>]`

Process all queued actions.

**Authority:** T3+

---

### `hace orch:drain [--graceful-timeout <sec>]`

Gracefully stop accepting new actions.

**Process:**
1. No new actions accepted
2. Finish in-flight actions
3. Release resources
4. Allow new actions to resume

---

### `hace orch:profile [--duration <sec>] [--output <fmt>]`

Profile orchestrator performance.

**Output formats:** json | csv | html

---

## 3. DAGE Commands (Flow & State Graph)

DAGE = Deterministic Acyclic Graph (Execution flow).

### `hace dage:flow <flow_id> [--visualize] [--expand]`

Show execution flow graph.

**Output:**
```
START
  ├─ [Validate Input]
  ├─ [Check Authority]
  ├─ [Allocate Resources]
  ├─ [Execute Logic]
  │   ├─ [Particle A]
  │   ├─ [Particle B]
  │   └─ [Particle C]
  ├─ [Reconcile State]
  └─ [Release Resources]
FINISH
```

---

### `hace dage:node <node_id> [--entry-state] [--exit-state]`

Inspect specific graph node.

**Shows:**
- Node inputs/outputs
- Pre/post state hashes
- Execution time
- Resource consumption

---

### `hace dage:graph [--engine <fap>] [--render <fmt>]`

Full flow DAG visualization.

**Formats:** ascii | svg | dot

---

### `hace dage:diff <v1> <v2> [--highlight-changes]`

Compare two flow versions.

---

## 4. RCOE Commands (Authority Engine)

RCOE = Reality Common Objects Engine (Authority management).

### `hace rcoe:matrix [--actor <id>] [--right <right_name>]`

View authority right matrix.

**Right names:**
- EngineExecute (can submit ArAction)
- LedgerWrite (can commit to Poly Ledger)
- Governance (can grant/revoke authority)
- System (system-level operations)

**Example:**
```bash
$ hace rcoe:matrix --actor user@example.com

┌──────────────────────────────────────┐
│ Authority Matrix for user@example... │
├────────────────┬────────┬────────────┤
│ Right          │ Granted│ Expiry     │
├────────────────┼────────┼────────────┤
│ EngineExecute  │ ✓      │ 2026-12-31 │
│ LedgerWrite    │ ✓      │ 2026-06-30 │
│ Governance     │ ✗      │ -          │
│ System         │ ✗      │ -          │
└────────────────┴────────┴────────────┘
```

---

### `hace rcoe:grant <actor> <right> [--expiry <date>] [--delegable]`

Grant authority right to actor.

**Authority:** T4+ (Governance)

**Example:**
```bash
$ hace rcoe:grant user@example.com EngineExecute --expiry 2027-01-01 --delegable

⚠️  Granting authority
   Actor: user@example.com
   Right: EngineExecute
   Expiry: 2027-01-01
   Delegable: YES

? Confirm [y/N]: y

✓ Authority granted
✓ Ledger entry: GRANT-2026-D1E2
✓ User notified
```

---

### `hace rcoe:revoke <actor> <right> [--force]`

Revoke authority right.

**Authority:** T4+ or authority issuer

---

### `hace rcoe:audit [--actor <id>] [--action <action_id>] [--since <time>]`

Audit log of all authority operations.

---

### `hace rcoe:ticket <ticket_id> [--verbose]`

Inspect AccessTicket.

**Shows:**
- Issued to
- Rights bundled
- Expiry
- Usage count
- Resource quota

---

## 5. DEV Commands (DevScope - Development)

Development authority context - **local-only, non-persistent**.

### `hace dev:scope --level <level> [--expires <duration>]`

Activate DevScope for development.

**Levels:**
```
D0: Read-only introspection
D1: Shadow execution
D2: Engine inspection
D3: Kernel probe (restricted)
```

**Authority:** T1+ (Developer)

**Example:**
```bash
$ hace dev:scope --level D1 --expires 1h

✓ DevScope activated
  Level: D1 (Shadow Execution)
  Session: DEV-2026-E3F4
  Expires: In 1 hour
  Local-only: YES

Available commands:
  hace dev:inspect
  hace dev:trace
  hace dev:shadow
  hace dev:revoke
```

---

### `hace dev:inspect <particle_id> [--full]`

Inspect particle/CEP/FEM (masked, shadow state).

**Returns:**
- Execution state (anonymized)
- Resource usage
- Performance metrics
- No sensitive data

---

### `hace dev:trace <action_id> [--detailed] [--timeline]`

Trace action execution path for debugging.

**14-step breakdown with:**
- Step timing
- Decision points
- Authority checks
- Resource allocations

---

### `hace dev:shadow <fap> [--input <json>] [--iterations <n>]`

Shadow execution - simulate without persistence.

**Example:**
```bash
$ hace dev:shadow mod-aar-payment --input '{"amount":100}' --iterations 3

Running shadow execution...

Iteration 1:
  ├─ Pre-state: 0xPRE1...
  ├─ Execution: OK
  └─ Post-state: 0xPOST1...

Iteration 2:
  ├─ Pre-state: 0xPRE2...
  ├─ Execution: OK
  └─ Post-state: 0xPOST2...

Iteration 3:
  ├─ Pre-state: 0xPRE3...
  ├─ Execution: OK
  └─ Post-state: 0xPOST3...

Consistency: PASS
No side effects: VERIFIED
```

---

### `hace dev:lease-map [--verbose]`

View RBC (Resource Bind Controller) lease map (D3 only).

**Shows:**
- Active resource leases (masked)
- Lifetime tracking
- Linear capability enforcement
- No modification allowed

---

### `hace dev:revoke`

Revoke DevScope session.

**Auto-revokes on:**
- Expiry
- Reboot
- Explicit revoke
- Session timeout

---

## 6. Diagnostic Commands

### `hace diagnose [--deep] [--export <fmt>]`

System-wide diagnostic.

**Checks:**
- ARE health
- k.mother status
- Kernel integrity
- Runtime pool
- MDA allocation
- Resource pressure

---

## Permission Matrix (ASOD v1.3.0)

| Command | Min Tier | Min Scope | Confirmation | Ledger |
|---------|----------|-----------|--------------|--------|
| ar:submit | T2 | EngineExecute | - | YES |
| ar:cancel | T2 | EngineExecute | YES | YES |
| ar:replay | T3 | Governance | - | YES |
| orch:flush | T3 | Governance | - | NO |
| orch:drain | T3 | Governance | YES | NO |
| rcoe:grant | T4 | Governance | YES | YES |
| rcoe:revoke | T4 | Governance | YES | YES |
| dev:scope | T1 | - | - | NO (local) |
| dev:shadow | T1 | - | - | NO (local) |
| dev:inspect | T1 | - | - | NO (local) |

---

## Integration with k.mother v1.3.0

Every `ar:submit` follows the **14-step pipeline**:

```
ar:submit → Submit → Flow Validate → Constitutional Filter → 
  Authority Gate → DIM Check → Resource Check → Priority → 
  ExecutionContext Bind → before_execute → State Gate → 
  execute → Reconcile → Ticket Consume → Release
```

**k.mother verdict** determines:
- Approval/Denial
- Ticket generation
- ExecutionContext binding
- Resource quota

---

## Development Notes

- [ ] ArAction submission engine
- [ ] Orchestrator queue management
- [ ] DAGE DAG builder & visualizer
- [ ] RCOE authority matrix
- [ ] DevScope validation & expiry
- [ ] Ticket lifecycle management
- [ ] Ledger integration for all mutations
- [ ] Performance profiling
- [ ] Audit trail (immutable)
