# Domain Actors - Industry-Specific Wrappers

Domain Actors are industry-specific wrappers for specialized actors.
Domain Actors la cac wrapper theo nganh cho cac actor chuyen biet.

## Overview

| Attribute | Value |
|-----------|-------|
| ID | AIL://cosda.domain.actors.canon.v1 |
| Intent | DECLARE_DOMAIN_ACTORS_MODEL |
| Status | CANON |
| Entity | Domain Actors |
| Version | 1.0.0 |

## Domain Wrappers

### Financial Domain

| Wrapper | Full Name | Examples |
|---------|-----------|----------|
| Banka | Banking Domain | Banka Vietcombank Digital, Banka JP Morgan Digital |
| Fina | Finance Domain | Fina Goldman Sachs Digital, Fina BlackRock Digital |

### Commerce Domain

| Wrapper | Full Name | Examples |
|---------|-----------|----------|
| Marda | Marketplace Domain | Marda Southeast Asia Exchange |
| Marta | Mart Alliance Domain | Marta Vietnam Retail Alliance |
| Trada | Trade Domain | Trada Global Trading Network |

### Corporate Domain

| Wrapper | Full Name | Examples |
|---------|-----------|----------|
| Corpa | Corporate Domain | Corpa Vingroup Digital Corp |
| Biza | Business Domain | Biza Startup Hub |

### Economic Domain

| Wrapper | Full Name | Examples |
|---------|-----------|----------|
| Econa | Economy Domain | Econa Vietnam Economic Zone |

### Specialized Domain

| Wrapper | Full Name | Examples |
|---------|-----------|----------|
| Techna | Technology Domain | Techna Vietnam Tech Alliance |
| Heala | Health Domain | Heala VN Digital Health Org |

## Headers

All domain actors have three headers:
- **Legal**: Domain-specific licenses and compliance
- **Finance**: Domain-specific treasury and operations
- **Operate**: Domain-specific processes and management

## Naming Convention

Pattern: `<domain> <name> <type/suffix>`