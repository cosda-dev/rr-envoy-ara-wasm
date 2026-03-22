# KDXE – Knowledge Extraction Engine

```yaml
header:
  id: ACPS://engine.me.kdxe.v1
  layer: processing
  stage: ontology_mapping
  input: refined_intent_graph
  output: knowledge_packet
  status: ACTIVE
```

**Scope:** Structured knowledge derivation — tạo knowledge packet sẵn sàng cho execution.

```yaml
functions:
  - entity_extraction        # trích xuất thực thể
  - prefix_normalization     # chuẩn hóa prefix
  - canonical_ontology_map   # ánh xạ ontology chuẩn
  - knowledge_packet_gen     # tạo gói tri thức thực thi

output_sample:
  knowledge_packet:
    canonical_entity: VN.Banka.Vietcombank
    domain: financial_systems
    geo_anchor: VN
    action_type: financial_query
    confidence: 0.94

output_contract:
  type: knowledge_packet
  next: Resolver Engine → Execution (LAPE|VAPE|MAPE)
```

**Pipeline:** `KRWE → [KDXE] → Resolver → [LAPE|VAPE|MAPE]`
