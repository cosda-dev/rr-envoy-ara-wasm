# LAPE – Language Alliance Processing Execute

```yaml
header:
  id: ACPS://engine.me.lape.v1
  layer: execution
  input: knowledge_packet
  output: execution_result
  status: ACTIVE
```

**Scope:** Textual command execution — thực thi action từ pipeline văn bản.

```yaml
trigger_from: LAME → RIPE → KRWE → KDXE → Resolver → [LAPE]

responsibilities:
  - execute_text_action      # thực thi lệnh văn bản
  - format_response          # định dạng kết quả
  - return_to_caller         # trả kết quả về HA
```

**Pipeline:** `... → Resolver → [LAPE] → HA Verify`
