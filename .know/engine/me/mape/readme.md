# MAPE – Media Alliance Processing Execute

```yaml
header:
  id: ACPS://engine.me.mape.v1
  layer: execution
  input: knowledge_packet
  output: media_execution_result
  status: ACTIVE
```

**Scope:** Media-triggered action execution — thực thi action từ ngữ cảnh media.

```yaml
trigger_from: MAME → RIPE → KRWE → KDXE → Resolver → [MAPE]

responsibilities:
  - execute_media_action     # thực thi lệnh từ media pipeline
  - bind_media_context       # gắn kết ngữ cảnh media vào kết quả
  - return_enriched_result   # trả kết quả giàu metadata
```

**Pipeline:** `media → MAME → ... → Resolver → [MAPE] → HA Verify`
