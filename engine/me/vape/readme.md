# VAPE – Voice Alliance Processing Execute

```yaml
header:
  id: ACPS://engine.me.vape.v1
  layer: execution
  input: knowledge_packet
  output: voice_execution_result
  status: ACTIVE
```

**Scope:** Voice-interactive execution loop — thực thi và phản hồi theo ngữ cảnh giọng nói.

```yaml
trigger_from: VAME → RIPE → KRWE → KDXE → Resolver → [VAPE]

responsibilities:
  - execute_voice_action     # thực thi lệnh từ voice pipeline
  - tts_response             # Text-to-Speech kết quả
  - session_continuity       # duy trì phiên hội thoại
```

**Pipeline:** `speech → VAME → ... → Resolver → [VAPE] → HA Verify`
