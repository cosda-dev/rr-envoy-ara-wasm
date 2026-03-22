# FES Template Generator - Quick Start Templates

## APE Template (Full Structure)

### Directory Structure
```
{ape_name}/
├── dna/
│   ├── identity.toml
│   ├── ownership.toml
│   └── traits.rs
├── core/
│   ├── orch.rs          # Orchestration
│   ├── hace.sio         # Runtime config
│   ├── ara.rs           # Authority binding
│   ├── dim.rs           # DIM context
│   └── ruleset.rs       # Policy enforcement
├── io/
│   ├── ipo.rs           # Input-Process-Output
│   ├── peg.rs           # Port-Execute-Gate
│   └── rac/             # Remote Actor Call protocols
│       ├── a2a.rs
│       ├── api.rs
│       └── ws.rs
├── x/                   # Extensions (vendor/AIA)
│   ├── plg/             # Plugins
│   ├── adt/             # Adapters
│   ├── wid/             # Widgets
│   ├── hok/             # Hooks
│   └── pkg/             # Packages
└── manifest.ail         # Artifact manifest + CAEM metadata
```

---

## Templates by Scale

### 1. NAP Template (Nano - Pure Function)

```rust
// dna/nap_{name}.rs
/// NAP: {name}
/// Purpose: {purpose}
/// Pure: Yes | Deterministic: Yes | Authority: None

pub fn {name}({params}: {types}) -> {return_type} {
    // 1-10 lines max
    // NO side effects
    // NO mutable state
    {implementation}
}
```

### 2. CAP Template (Micro - Stateful Module)

```rust
// dna/cap_{name}.rs
/// CAP: {Name}
/// Stateful: Yes | Thread-safe: {yes/no}

pub struct {Name} {
    {private_state}
}

impl {Name} {
    pub fn new({init_params}) -> Self { }
    pub fn {method}(&self, {params}) -> Result<{T}> { }
}

impl Drop for {Name} {
    fn drop(&mut self) { /* cleanup */ }
}
```

### 3. APE Template (Mini - Service)

See full directory structure above.

---

## Manifest Template

```yaml
# manifest.ail
header:
  id: AIL://{domain}.{ape_name}.v{version}
  intent: EXECUTE_LOGIC
  status: ACTIVE

metadata:
  name: "{ApeNamespace}"
  version: "{semver}"
  particle_type: "APE"
  
caem:
  scale: "mini"
  topology:
    parent: "{parent_engine_id}"
    children: ["{cap1}", "{cap2}"]
    
authority:
  scope: "AS | TI | PI | HI"
  ara_bitmask: "0x{hex}"
  
artifacts:
  wasm: ["{name}.wasm"]
  dependencies: ["{dep1}.amo", "{dep2}.rco"]
```

---

*CSA - FES Template Generator v1.0*
