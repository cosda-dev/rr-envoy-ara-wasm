# ARA - Actor Right Action

ARA is the rights model for actors based on Rust Ownership/Memory safety theory.
ARA la mo hinh quyen cho actors dua tren Rust Ownership/Memory safety theory.

## Overview

| Attribute | Value |
|-----------|-------|
| ID | AIL://cosda.ara.rights.canon.v1 |
| Intent | DECLARE_ACTOR_RIGHT_ACTION_MODEL |
| Status | CANON |
| Entity | ARA |
| Version | 1.0.0 |

## Foundation

Based on Rust Ownership/Memory Safety Theory:
- **Ownership**: Every resource has exactly one owner
- **Borrowing**: Resources can be borrowed with rules
- **Lifetimes**: Resources have defined lifetimes
- **Safety**: Memory safety through ownership rules

RW (Reality World) Legal Alignment:
- Legal ownership maps to Rust ownership
- Legal rights map to Rust borrowing
- Legal terms map to Rust lifetimes
- Legal safety maps to Rust safety

## Rights Types

| Right Type | Rust Equivalent | RW Equivalent | Capabilities |
|------------|-----------------|---------------|--------------|
| Ownership Right | Ownership (move) | Legal ownership | Read, Write, Transfer, Destroy |
| Borrow Right | Borrowing (&T, &mut T) | License/Lease | Read (immutable), Write (mutable) |
| Delegate Right | Reference with lifetime | Power of Attorney | Act on behalf, Limited scope |

## ARA Rules

| Rule | Rust | Reality World |
|------|------|---------------|
| Single Ownership | Each resource has one owner | Clear legal ownership |
| Borrow Rules | Multiple immutable OR one mutable | Multiple read OR one write license |
| Lifetime Rules | Lifetime annotations | Legal term limits |
| Safety Guarantees | No dangling pointers | No invalid claims |

## Action Types

| Action | Rust Equivalent | Permission |
|--------|-----------------|------------|
| Read | &T | Read-only |
| Write | &mut T | Read-write |
| Transfer | move | Full transfer |
| Delegate | &mut T with lifetime | Delegated authority |
| Execute | Function call | Execution right |

## Integration

- **OAE**: O (ownership) - ARA defines ownership rights
- **APE**: E (execute) - ARA gates execution
- **Headers**: Legal header - ARA maps to legal rights
- **Mada**: Governance - ARA enables rights-based voting