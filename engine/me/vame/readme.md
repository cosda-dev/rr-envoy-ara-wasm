# VAME – Voice Alliance Macro Engine

```yaml
header:
  id: ACPS://engine.me.vame.v1
  layer: ingestion
  input: speech
  output: structured_text
  status: ACTIVE
```

**Scope:** Speech → structured command — chuyển đổi giọng nói thành intent có cấu trúc.

```yaml
functions:
  - asr                     # Automatic Speech Recognition
  - intent_segmentation     # phân đoạn intent
  - prosody_interpretation  # diễn giải ngữ điệu
  - voice_to_prefix_mapping # ánh xạ giọng → prefix

output_contract:
  type: structured_text
  next: RIPE
```

**Pipeline:** `speech → [VAME] → RIPE → KRWE → KDXE → VAPE`
