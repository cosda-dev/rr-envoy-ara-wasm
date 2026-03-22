# COSDA Knowledge Base - Alliance Architecture Documentation

```yaml
metadata:
  version: "1.0.0"
  created: 2026-03-07
  author: CSA (Chief System Architect)
  classification: Canon Architecture
  locale: vi-85 (Vietnamese 85% + English 15%)
```

## Overview

This knowledge base contains comprehensive architecture documentation for the **COSDA (Civilization Operating System - Decentralized Architecture)** ecosystem, including:

- **Core Models**: O-A-E Model, ARA (Actor Right Action)
- **Alliance Types**: Allia classification system (Alliah, Alliab, Allio, Alliag, Mada, Coma, etc.)
- **Nation Types**: Sodina (Digital Nation), Sorena (Reality Nation)
- **Citizenship**: Rosizen (Alliance Citizens)
- **Execution**: APE (Actor Process Executor)
- **DAO Evolution**: Mada (DAO 2.0)

## Directory Structure

```
T:/aa/.know/cosda/
├── README.md                          # This file
├── metadata.yaml                      # Knowledge base metadata
│
├── c-csa-oae-model.ail               # O-A-E Model (Ownership-Actor-Execute)
├── c-csa-ape-architecture.ail        # APE (Actor Process Executor)
├── c-csa-ara-architecture.ail        # ARA (Actor Right Action)
│
├── allia/                            # Alliance Types
│   └── c/
│       └── csa-allia-types.ail       # Complete Allia classification
│
├── mada/                             # Mada (DAO 2.0)
│   └── c/
│       └── csa-mada-architecture.ail # DAO 2.0 architecture
│
├── sodina/                           # Digital & Reality Nations
│   └── c/
│       └── csa-sodina-sorena-architecture.ail
│
└── rosizen/                          # Alliance Citizens
    └── c/
        └── csa-rosizen-architecture.ail
```

## Key Concepts

### O-A-E Model
Every entity in Alliance has three components:
- **O (Ownership)**: Legal ownership (Alliah, Alliab, Mada, etc.)
- **A (Actor)**: Identity and capability (A1: Authority, A2: Agent, A3: Artifact)
- **E (Execute)**: Execution engine (APE with IPO/PEG/FES patterns)

### Alliance Types (Allia)
- **Alliah**: Alliance Human (individual citizen)
- **Alliab**: Alliance Business (corporation)
- **Allio**: Alliance Organization (non-profit)
- **Allia**: Alliance (nation-level)
- **Alliag**: Alliance AI Agent
- **Mada**: Macro Decentralized Actors (DAO 2.0)
- **Coma**: Community Alliance
- **Netra**: Network Alliance
- **Feda**: Federation Alliance
- Domain-specific: Banka, Corpa, Marda, Techna, Heala, etc.

### Identity System
- **FID (Federation ID)**: Primary identity (alice@sodina-vietnam.org)
- **RID (Rosizen ID)**: Instance identifier (rid://alice@sodina-vietnam.org/001)
- **AID (Actor ID)**: Actor identifier (aid://domain/type/id)

### APE Engine Patterns
- **IPO**: Input → Process/Pass → Output
- **PEG**: Port → Execute → Gate
- **FES**: Fractal Engine Structure (core/ → mod/ → x/)

### ARA (Actor Right Action)
Built on:
- **Rust Ownership Theory**: Ownership, borrowing, lifetime
- **Real World Legal**: Property law, contract law, liability

## Navigation Guide

### For Architects
1. Start with: `c-csa-oae-model.ail`
2. Then read: `c-csa-ara-architecture.ail`
3. Understand execution: `c-csa-ape-architecture.ail`

### For Business Users
1. Start with: `allia/c/csa-allia-types.ail` (understand entity types)
2. Then read: `rosizen/c/csa-rosizen-architecture.ail` (citizenship)
3. For organizations: `mada/c/csa-mada-architecture.ail` (DAO 2.0)

### For Nation Builders
1. Start with: `sodina/c/csa-sodina-sorena-architecture.ail`
2. Understand citizens: `rosizen/c/csa-rosizen-architecture.ail`
3. Understand governance: `mada/c/csa-mada-architecture.ail`

## File Naming Convention

```
<location>-<actor>-<name>.<extension>

Where:
- location: c (canon) or x (draft)
- actor: csa (Chief System Architect), crd (Chief Research Director), etc.
- name: Descriptive name
- extension: .ail (AIL format), .md (Markdown), .yaml (YAML)

Examples:
- c-csa-oae-model.ail
- x-crd-experimental-feature.ail
```

## AIL Format

All `.ail` files use **AIL (Alliance Intent Language)**:
- Hybrid: Markdown (Vietnamese narrative) + YAML (English machine-readable)
- Policy: 85% Vietnamese context + 15% English precision
- Structure: Header (100% EN) + Narrative (VI) + Technical (EN keys, VI labels)

## Integration with COSDA Stack

These architectures integrate with:
- **Helio**: Immutable storage, causality ledger
- **Comet**: Constitutional messaging, CPS protocol
- **Hace**: Actor runtime, execution environment
- **Rada**: Actor development platform
- **Royda**: Governance engine, yield distribution

## Version History

- v1.0.0 (2026-03-07): Initial knowledge base creation
  - O-A-E Model
  - Allia Types
  - Mada (DAO 2.0)
  - Sodina & Sorena
  - Rosizen
  - APE Architecture
  - ARA (Actor Right Action)

## Contributing

For architecture updates:
1. Create draft in `x/` directory
2. Review and refine
3. Move to `c/` when canonized
4. Update this README

## References

- Alliance Constitution: (TBD)
- ROSA Architecture: T:/docs/rosa/royda/*
- Helio Architecture: T:/helio/.know/cosda/helio/*
- Comet Architecture: T:/helio/.know/cosda/comet/*
- Hace Architecture: T:/helio/.know/cosda/hace/*

---

**"From code to civilization: Architecture for the digital age"**

**"O-A-E: Ownership, Actor, Execute - The trinity of digital existence"**
