# RIPE – Raw Information Processing Engine

> **"Cổng thông minh chuyển đổi Raw Information → Structured Knowledge"**

```yaml
header:
  id: ACPS://engine.me.ripe.v1
  layer: processing
  stage: syntax_parsing
  input: normalized_text | structured_text | contextual_metadata
  output: raw_intent_graph
  status: ACTIVE
```

**Scope:** First-stage parsing — xây dựng đồ thị intent thô từ mọi nguồn ingestion.

```yaml
functions:
  - syntax_tree_construction  # xây cây cú pháp
  - entity_recognition        # nhận diện thực thể
  - raw_intent_graph          # tạo đồ thị intent thô

output_sample:
  raw_intent_graph:
    subject: VN.Banka.Vietcombank
    action: query
    object: interest_rate

output_contract:
  type: raw_intent_graph
  next: KRWE
```

**Pipeline:** `[LAME|VAME|MAME] → [RIPE] → KRWE`

---

## 📚 Documentation

For complete documentation, see:
- **[Main Documentation](INDEX.ail)** - Full overview and architecture
- **[Canonical Specification](c/ripe-canonical-spec.v1.0.0.ail)** - CSA-sealed core specification
- **[Advanced Features](d/ripe-advanced-features.draft.ail)** - AI-enhanced processing proposals

---

## 🎯 Enhanced Capabilities

### Multi-Language Support
- **Source Languages**: zh, vi, ar, en, fr, it, ja, ko
- **Translation Pairs**: zh/vi/ar ↔ en/fr/it
- **Format Support**: Text, Voice, Video, Images

### AIL Output
Converts all input formats to **Alliance Intent Language (AIL)** - hybrid markdown + yaml format for structured knowledge representation.

---

*Last updated: 2026-03-18*
