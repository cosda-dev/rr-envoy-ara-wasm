# KRWE – Knowledge Refinement Engine

```yaml
header:
  id: ACPS://engine.me.krwe.v1
  layer: processing
  stage: semantic_alignment
  input: raw_intent_graph
  output: refined_intent_graph
  status: ACTIVE
```

**Scope:** Semantic disambiguation — làm rõ ngữ nghĩa, giải quyết xung đột authority.

```yaml
functions:
  - context_weighting        # trọng số ngữ cảnh
  - authority_validation     # kiểm tra thẩm quyền prefix
  - conflict_resolution      # phân xử xung đột (ISO vs Regional)
  - knowledge_graph_alignment # căn chỉnh knowledge graph

authority_integration:
  - Prefix Constitutional Charter
  - Resolution Priority Hierarchy
  - ISO Sovereignty Rule
  - DNS Binding Model

conflict_example:
  input: "Query ASEAN Banka Vietcombank"
  resolution:
    check: "Does ASEAN regulate Vietcombank?"
    rule: "VN sovereignty overrides"
    output: VN.Banka.Vietcombank

block_conditions:
  - prefix_invalid
  - geo_conflict_unresolved
  - authority_precedence_violated

output_contract:
  type: refined_intent_graph
  next: KDXE
```

**Pipeline:** `RIPE → [KRWE] → KDXE`
