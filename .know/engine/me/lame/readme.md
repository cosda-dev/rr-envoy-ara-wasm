# LAME – Language Alliance Macro Engine

```yaml
header:
  id: ACPS://engine.me.lame.v1
  layer: ingestion
  input: text
  output: normalized_text
  status: ACTIVE
```

**Scope:** Text-based command ingestion — cửa ngõ xử lý ngôn ngữ viết.

```yaml
functions:
  - language_detection      # phát hiện ngôn ngữ
  - tokenization            # phân tách token
  - prefix_extraction       # trích xuất prefix (VN.Banka.*)
  - grammar_normalization   # chuẩn hóa cú pháp

output_contract:
  type: normalized_text
  next: RIPE
```

**Pipeline:** `text → [LAME] → RIPE → KRWE → KDXE`
