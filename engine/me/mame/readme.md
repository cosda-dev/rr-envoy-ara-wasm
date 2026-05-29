# MAME – Media Alliance Macro Engine

```yaml
header:
  id: ACPS://engine.me.mame.v1
  layer: ingestion
  input: media          # image | video | audio
  output: contextual_metadata
  status: ACTIVE
```

**Scope:** Image/video-based command context — trích xuất ngữ cảnh từ media.

```yaml
functions:
  - media_metadata_extraction  # trích xuất metadata
  - object_recognition         # nhận diện đối tượng
  - contextual_trigger_binding # liên kết trigger ngữ cảnh

output_contract:
  type: contextual_metadata
  next: RIPE
```

**Pipeline:** `media → [MAME] → RIPE → KRWE → KDXE → MAPE`
