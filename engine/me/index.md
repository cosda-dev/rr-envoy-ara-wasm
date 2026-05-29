# ACPS – Alliance Cognitive Processing Stack
## Macro Engine Registry · `me/`

```yaml
header:
  id: ACPS://engine.me.index.v1
  intent: DECLARE_SCHEMA
  status: ACTIVE
  locale: vi-85
```

---

## Architecture

```
Voice/Text/Media
       ↓
 [Ingestion Layer]     LAME · VAME · MAME
       ↓
 [Processing Layer]    RIPE → KRWE → KDXE
       ↓
  Resolver Engine      (prefix validation)
       ↓
 [Execution Layer]     LAPE · VAPE · MAPE
```

---

## Engine Registry

```yaml
ingestion:
  lame: { input: text,   output: normalized_text,       next: RIPE }
  vame: { input: speech, output: structured_text,       next: RIPE }
  mame: { input: media,  output: contextual_metadata,   next: RIPE }

processing:
  ripe: { stage: syntax_parsing,    input: any_ingestion,      next: KRWE }
  krwe: { stage: semantic_alignment,input: raw_intent_graph,   next: KDXE }
  kdxe: { stage: ontology_mapping,  input: refined_intent_graph, next: Resolver }

execution:
  lape: { trigger: LAME-path, output: text_result   }
  vape: { trigger: VAME-path, output: voice_result  }
  mape: { trigger: MAME-path, output: media_result  }
```

---

## Integrity Constraints

```yaml
constraints:
  - "Deterministic: same input → same output"
  - "Prefix-aware: mọi entity phải qua prefix validation"
  - "ISO-compliant: tuân thủ sovereignty rule"
  - "Authority-bound: KRWE block nếu prefix invalid / geo conflict"
  - "No self-authority: execution engines không tự cấp quyền"
```
