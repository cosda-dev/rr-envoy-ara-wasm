# HKT-Lite — Operation Flows
> Artifact: `05-operation-flows.md` | Layer: Pipeline | Status: CANONICAL_DRAFT

---

## Tổng quan Pipeline

```
[HTML Export / Raw Input]
        ↓
[4.1] Vibe Artifact Extraction
        ↓ (.ail files raw)
[4.2] Multi-Artifact Splitter
        ↓ (split particles)
[4.3] Topic Ontology Injection
        ↓ (tagged particles)
[4.4] Particle Dependency Extraction (PDE)
        ↓ (dependency_graph.json)
[4.5] Crystallization & Canonization Flow
        ↓
[CAP / CEP / CFP → ARE]
```

---

## 4.1 Vibe Artifact Extraction (Plg-ChatGPT-Extractor)

### Mục đích
Trích xuất artifact từ file HTML export của ChatGPT / AI conversation tools.

### Input
```
File: *.html  (exported từ ChatGPT shared conversation)
```

### Process Chi tiết

**Step 1 — Parse HTML:**
```python
# Không parse dynamic JS
# HTML → structural DOM → canonical tree
parser = StaticHTMLParser(mode="structural")
dom_tree = parser.parse(html_file)
```

**Step 2 — Extract Conversation Turns:**
```
Trích xuất các đoạn hội thoại theo turn:
  [user] → [assistant] → [user] → ...
```

**Step 3 — Prefix Classification:**
```
Phân loại prefix dựa trên nội dung:
  "Formal spec" xuất hiện → prefix: "spc-"
  "Blueprint" xuất hiện   → prefix: "bpt-"
  "Protocol" xuất hiện    → prefix: "ptc-"
  (fallback)              → prefix: "drt-"
```

**Step 4 — Content Normalization:**
```
- Chuẩn hóa encoding (UTF-8)
- Strip HTML artifacts (formatting tags)
- Normalize whitespace
- Extract code blocks separately
```

### Output
```
Destination: x/<actor>/vibe/py-extractor/
Files: <prefix>-<slug>-<hash>.ail (raw, untagged)
```

### Constraints
```yaml
constraints:
  - no_dynamic_js_parse: true
  - size_limit: bounded (configurable)
  - output_lane: contribution (x/) only
  - status_on_output: draft
```

---

## 4.2 Multi-Artifact Splitter Engine

### Mục đích
Chia một file `.ail` dài từ bước Vibe Extraction thành nhiều particle độc lập.

### Input
```
File: <prefix>-<long-conversation>.ail  (từ bước 4.1)
```

### Boundary Detection Rules

```yaml
split_triggers:
  heading_change:
    rule: "New H1/H2 heading = new particle boundary"
    confidence: HIGH

  prefix_shift:
    rule: "Semantic intent changes (spc- → code-)"
    confidence: HIGH

  topic_divergence:
    rule: "Topic vector distance > threshold"
    confidence: MEDIUM

  temporal_marker:
    rule: "Explicit 'Next:' / 'Moving to:' markers"
    confidence: HIGH

  length_cap:
    rule: "Single particle max: 4000 tokens"
    confidence: LOW  # soft limit only
```

### Output
```
Destination: x/<actor>/vibe/split/
Files: Nhiều .ail mới, mỗi file = 1 particle tiềm năng
Naming: <original_prefix>-<segment_n>-<slug>.ail
```

---

## 4.3 Topic Ontology Injection

### Mục đích
Tự động gán **topic tags chuẩn** từ Ontology Canon vào các particle sau khi split.

### Input
```
Files: *.ail (sau bước 4.2, chưa có tags)
```

### Process

**Step 1 — Keyword Extraction:**
```python
# Trích xuất keywords từ title + content
keywords = extract_keywords(particle.title, particle.content)
# Ví dụ: ["SDME", "storage", "state", "mmdb", "shard"]
```

**Step 2 — Ontology Matching:**
```python
# So khớp với Ontology Canon KIB
matches = ontology_canon.match(keywords)
# "SDME" → t:infra.storage.sdme
# "shard" → t:infra.storage
# "state" → t:runtime.state
```

**Step 3 — Tag Assignment:**
```yaml
# Tags được thêm vào header của particle:
tags:
  - "t:infra.storage"       # topic tag
  - "t:infra.storage.sdme"  # specific topic
  - "d:runtime"             # domain
  - "e:engine.sdme"         # entity
```

### Tag Schema

| Prefix | Type | Ví dụ |
|--------|------|-------|
| `t:` | Topic tag | `t:infra.storage.sdme` |
| `d:` | Domain | `d:runtime`, `d:governance` |
| `e:` | Entity | `e:engine.qite` |
| `l:` | Layer | `l:crystallized`, `l:surface` |

### Output
```
Files: .ail được cập nhật với tags trong YAML header
```

---

## 4.4 Particle Dependency Extraction (PDE)

### Mục đích
Phân tích network của particles trong một conversation để xây dựng **dependency graph**.

### Input
```
Particles: Tập .ail từ cùng một conversation
           (có thể từ nhiều actors: x/t3c/..., x/cursor/...)
```

### Dependency Detection Methods

**Method 1 — Explicit Reference (Confidence: HIGH)**
```
"depends on X" / "requires Y" / "extends Z"
→ Edge: A depends_on B
```

**Method 2 — Ontology Overlap (Confidence: MEDIUM)**
```
Tags overlap > threshold
→ Edge: A relates_to B
```

**Method 3 — Temporal Ordering (Confidence: MEDIUM)**
```
A mentioned before B in conversation
A's content provides context for B
→ Edge: A precedes B
```

**Method 4 — Prefix Relationship (Confidence: HIGH)**
```
"spc-" particle → "code-" particle (same slug)
→ Edge: A crystallizes_to B
```

### Output Format — `dependency_graph.json`

```json
{
  "graph_id": "<sha256>",
  "conversation_id": "...",
  "generated_at": "...",
  "actors": ["t3c.trae", "hi.t3g", "cursor"],
  "nodes": [
    {
      "id": "kip/x/t3c/spc-sdme-v1.ail",
      "particle_type": "KIP",
      "actor": "t3c.trae",
      "status": "candidate"
    }
  ],
  "edges": [
    {
      "from": "kip/x/t3c/spc-sdme-v1.ail",
      "to": "rep/x/cursor/code-sdme-impl.ail",
      "relation": "crystallizes_to",
      "confidence": 0.9
    }
  ]
}
```

---

## 4.5 Crystallization & Canonization Flow

### Phase 1 — Crystallization

```
Điều kiện để particle đạt "crystallized":
1. Status = "candidate" (đã qua review)
2. Tất cả dependencies đã ổn định (status ≥ candidate)
3. Không có cycle trong dependency graph
4. Không có unresolved conflicts
5. Content hash stable (không thay đổi trong N days)

Kết quả:
→ Status: candidate → crystallized
→ Sẵn sàng để compile thành CEP bởi APE Compiler
→ UP-128 header được sinh ra
```

### Phase 2 — Canonization

```
Điều kiện cao hơn:
1. Status = "crystallized"
2. Multi-actor quorum đạt (trọng số đủ lớn)
3. Stability period trôi qua (e.g., 48h không thay đổi)
4. HI seal được cấp

Kết quả:
→ Particle được MOVE từ x/ → canon/ (trong KGI index)
→ Nội dung chuyển từ SRBE → FRBE (dưới dạng C-block)
→ Hash được anchor lên PLB
→ Status: canonized (immutable)
```

### Crystallization State Machine

```
[draft]
   ↓  (review complete)
[candidate]
   ↓  (deps stable + no cycle)
[crystallized]
   ↓  (quorum + HI seal)
[canonized]
   ↓  (PLB anchoring)
[block] ← hash-locked forever
```

### APE Compiler Integration

```
Input: crystallized particle (.ail)
Process:
  1. Read .ail content
  2. Generate UP-128 header
  3. Compile payload to target format
  4. Output: <record_id>.ae (or .wasm for CFP)

Compile targets:
  CAP → .ape / .ae
  CEP → .ae
  CFP → .wasm
```
