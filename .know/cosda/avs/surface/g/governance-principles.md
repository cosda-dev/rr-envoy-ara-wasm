# SURFACE FACTORY — Governance Principles

> "Quyen nang khong ngu trong code, no ngu trong authority chain."

---

## I. Principle Stack

```
HI (Human Intelligence)
  ↓ delegates to
NKC (Rules Engine)
  ↓ gates
ACM (Authority Context Manager)
  ↓ provides context to
SurfaceRuntime
  ↓ authorizes
UI Components
```

---

## II. The 5 Governance Pillars

### Pillar 1: Surface is Pure View

Surface khong duoc thuc thi bat ky business logic nao.
Moi action phai duoc routed qua Adapter -> APE -> NKC.

```
WRONG: CosdaConsole directly calls engine.execute()
RIGHT: CosdaConsole -> ConsoleEvent -> QPI Adapter -> APE -> NKC verdict
```

### Pillar 2: Authority is Always Visible

User phai luon thay ro minh dang o authority level nao.
- QID display trong header (voi authority color)
- Authority badge (HI/POLICY/NODE/SYSTEM)
- Components tu khoa/hien thi lock icon khi khong du quyen

### Pillar 3: Fractal Consistency

Moi platform (Win/Web/App) phai nhin giong nhau.
Dieu nay khong can thoa luan — no la invariant.

### Pillar 4: Semantic Colors Never Change

`hi = #00E5FF` tren moi platform, moi theme, moi language.
Day la ky hieu — khong phai trang tri.

### Pillar 5: Knowledge Sovereignty

Chi HI moi co quyen di chuyen knowledge co ascWeight > 0.8.
Di chuyen knowledge = hanh dong co trong luong — phai co thuc quyen.

---

## III. Release Governance

```yaml
release_gates:
  before_commit:
    - [ ] All NKC rules passing
    - [ ] No raw hex colors (all via CosdaTheme)
    - [ ] No direct engine calls from UI
    - [ ] Responsive tested at 900px, 1280px, 1600px
    - [ ] AnimationController disposed in all widgets

  before_merge:
    - [ ] Component registry updated (component-registry.ail)
    - [ ] Knowledge docs updated if new behavior added
    - [ ] d/flutter-implementation.md updated if new patterns

  before_deploy:
    - [ ] Authority tests: HI bypass, locked states
    - [ ] Drag & Drop: authority gate tested
    - [ ] Multi-split: min/max constraints tested
    - [ ] Responsive: all 3 breakpoints verified
```

---

## IV. Who Can Modify What

```yaml
modification_authority:
  layout_topology:
    requires: hi
    reason: "5 regions are locked — only HI can declare topology change"

  semantic_colors:
    requires: policy
    reason: "Color = authority signal — policy level reviews changes"

  nkc_rules:
    requires: policy
    reason: "NKC rules govern behavior — policy level must approve"

  new_components:
    requires: node
    reason: "Any dev can add components within the existing framework"

  theme_variants:
    requires: node
    reason: "New themes must not violate semantic_color_invariant"

  experiments:
    requires: node
    reason: "x/ folder is open for exploration"
```