# Runtime Specification & Integration

> **Zone:** `r/` (Runtime/Reference)  
> **Owner:** CSA, CTO  
> **Status:** ACTIVE  
> **Path:** `ha:/.know/topics/hace-cli/r/runtime-spec.md`

---

## Overview

Đặc tả runtime cho Hace CLI - cách hệ thống hoạt động khi được triển khai.

---

## 1. Binary & Execution

### Build Configuration

```bash
# From workspace root
$ cargo build --release --bin hace

# Output
artifacts/
├── hace (Linux/macOS)
└── hace.exe (Windows)

# Size: ~8-12 MB (stripped)
# Startup: < 100ms
```

### Installation

```bash
# Copy to system PATH
$ cp artifacts/hace /usr/local/bin/
$ hace --version
# Hace CLI v1.0.0 (build 2026-03-19)
```

---

## 2. Environment Variables

```bash
# Required
HA_ROOT          # Workspace root (default: cwd or from ha.workspace.json)
HA_KEY           # API key for Helio (optional, for ha:// paths)

# Optional
HACE_DEBUG       # Enable debug logging (0,1,2)
HACE_EXPERIMENTAL # Enable experimental features (0,1)
HACE_OFFLINE     # Offline mode (no Helio/AKM calls)
HACE_LEDGER      # Ledger endpoint (default: helio://default)
HACE_LOG_LEVEL   # Log level (debug, info, warn, error)
HACE_PARALLEL    # Number of parallel workers (default: CPU count)
```

---

## 3. Context Detection

### Automatic Context Loading

Khi `hace` được chạy, nó tìm kiếm (theo thứ tự):

1. Current directory: `./ha.workspace.json`
2. Parent directories: Walk up to find it
3. Environment: `$HA_ROOT/ha.workspace.json`
4. Global config: `~/.hace/config.yaml`
5. Current directory (fallback): Treat as `ha://`

### Example

```bash
$ cd /home/user/projects/payment-gateway
$ hace fem:list

# Step 1: Check ./ha.workspace.json
# Step 2: Check ../ha.workspace.json...
# Step 3: Found at ../../../../ha.workspace.json
# Context loaded: t:/hace (Hacer workspace)
# Current project: payment-gateway (ARN-FEM-2026-PGWY)

✓ Listing engines...
```

---

## 4. Command Execution Pipeline

```
┌──────────────────────────────┐
│ User Input: hace <cmd> <args>│
└──────────────┬───────────────┘
               ↓
        ┌─────────────┐
        │ Parse Shell │
        └──────┬──────┘
               ↓
    ┌──────────────────────┐
    │ Detect Context       │
    │ (ha.workspace.json)  │
    └──────┬───────────────┘
           ↓
   ┌───────────────────────┐
   │ Validate Authority    │
   │ (check permission)    │
   └───────┬───────────────┘
           ↓
   ┌─────────────────────┐
   │ Load RC Frames      │
   │ (from .know/c)      │
   └───────┬─────────────┘
           ↓
   ┌─────────────────────┐
   │ Execute Command     │
   │ (apply vibe-check)  │
   └───────┬─────────────┘
           ↓
   ┌─────────────────────┐
   │ Validate Output     │
   │ (RC Frame match)    │
   └───────┬─────────────┘
           ↓
   ┌──────────────────────┐
   │ Commit to Ledger     │
   │ (if state changed)   │
   └───────┬──────────────┘
           ↓
   ┌──────────────────┐
   │ Return Result    │
   │ + Ledger Hash    │
   └──────────────────┘
```

---

## 5. Output Formatting

### Default Output (Smart Detection)

```bash
# If terminal supports colors & Unicode: Pretty table
$ hace fem:list
┌────┬──────────────┬──────┬─────────┐
│ ID │ Name         │ FEH  │ Status  │
└────┴──────────────┴──────┴─────────┘

# If piped: CSV/JSON (auto-detect)
$ hace fem:list | grep payment
ARN-FEM-2026-PGWY,payment-gateway,0xAB,ACTIVE

# Force format with --format
$ hace fem:list --format=json
[{"id":"ARN-FEM-2026-PGWY","name":"payment-gateway",...}]
```

---

## 6. Error Handling

### Error Codes

```
0     = Success
1     = General error
2     = Syntax error / Invalid argument
3     = Permission denied
4     = Not found
5     = State conflict
10    = Authority violation
20    = RC Frame mismatch
30    = Ledger commit failed
40    = Helio/AKM connection error
255   = Unknown error
```

### Error Messages

```bash
$ hace nep:create invalid-name --engine XX

Error: Invalid part name "invalid-name"
       Names must match pattern: [a-z0-9]+-[a-z0-9]+

Examples:
  hace nep:create plg-stripe-payment --engine ARN...
  hace nep:create adt-auth-oauth --engine ARN...

Fix: Choose a valid name and try again.
Exit code: 2
```

---

## 7. Performance & Limits

### Constraints

```yaml
CommandExecution:
  timeout: 300s         # 5 minutes default
  max_output: 100MB     # Prevent memory leaks
  max_ledger_batch: 1000  # Batch size for Ledger

Engine:
  max_size: 10GB        # Max engine artifact size
  max_neps_per_engine: 1000
  max_ceps_per_engine: 100

CLIResources:
  max_parallel_jobs: CPU_COUNT
  max_memory: 1GB
  connection_pool: 50

RateLimiting:
  api_calls_per_sec: 100
  ledger_writes_per_min: 60
  a2a_tunnels: 100
```

---

## 8. Logging

### Log Levels

```
debug:  Detailed internal state (dev only)
info:   Normal operations
warn:   Recoverable issues
error:  Critical failures
```

### Log Output

```bash
# To stderr (always)
$ hace fem:new --debug 2>debug.log

# To file
$ export HACE_LOG_FILE=/var/log/hace.log

# Structured JSON logs (for aggregation)
$ export HACE_LOG_FORMAT=json
$ hace fem:new ... | jq .
```

---

## 9. Integrations

### Helio Cloud Connection

```bash
# Auto-connect (if ~/.hace/helio-key exists)
$ hace cep:publish

# Manual authentication
$ hace auth:login
  ? Helio API Key: [hidden]
  ✓ Authenticated as: user@example.com
```

### AKM (Actionable Knowledge Marketplace)

```bash
# Auto-sync available when Helio authenticated
$ hace a2a:establish <agent1> <agent2>
# Uses AKM for agent lookup & matching
```

---

## 10. Deployment Modes

### Development Mode

```bash
export HACE_MODE=dev
$ hace fem:new ... --boundary edge

# Features:
# • Relaxed vibe checking
# • Local-only commits (no Ledger)
# • Shorter timeouts
# • Verbose logging
```

### Production Mode (Default)

```bash
# Features:
# • Strict compliance checks
# • Mandatory Ledger commits
# • Authority verification
# • Error recording
```

### Offline Mode

```bash
export HACE_OFFLINE=1
$ hace check --all

# Works without network
# But cannot verify/commit to Ledger
```

---

## 11. Development Notes

- [ ] CLI binary optimization
- [ ] Startup time profiling
- [ ] Memory leak detection
- [ ] Concurrent command handling
- [ ] Signal handling (SIGTERM graceful shutdown)
- [ ] Log rotation strategies
- [ ] Health check endpoint
- [ ] Metrics export (Prometheus format)
