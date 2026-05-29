# DESIGN DECISIONS — Surface Factory

> Ghi lai cac quyet dinh thiet ke quan trong va ly do.

---

## DD-001: Flutter over Web (2026-01)

**Decision:** Su dung Dart/Flutter lam nen tang chinh.

**Reasons:**
- Cross-platform: Win + Web + App tu 1 codebase
- Deterministic rendering (pixel-perfect fractal consistency)
- Strong type system (authority model)
- Flutter DevTools (performance profiling)

**Alternatives considered:** React Native, Electron, Tauri

---

## DD-002: Riverpod over Provider/Bloc (2026-01)

**Decision:** Riverpod cho tat ca state management.

**Reasons:**
- No BuildContext dependency (works outside widget tree)
- Derived providers (pipelineStateProvider)
- Simple Notifier pattern
- Easy testing

---

## DD-003: 5 Fixed Regions (2026-02)

**Decision:** Layout topology bi khoa — khong cho extend.

**Reasons:**
- Fractal invariance: user co the predict layout tren moi device
- Reduces cognitive load
- Simplifies adapter development

**Tradeoff:** Less flexible, but fractal is the goal.

---

## DD-004: Semantic Colors as Authority Signals (2026-02)

**Decision:** Colors encode authority, not aesthetics.

**Reasons:**
- User can instantly identify who has power (hi = cyan = override)
- No ambiguity in multi-user scenarios
- Theme changes cannot break authority visibility (semantic_color_invariant)

---

## DD-005: SurfaceRuntime as Single Gate (2026-02)

**Decision:** Tat ca UI events phai qua SurfaceRuntime.

**Reasons:**
- Single audit point
- Authority chain consistency
- No bypass possible from UI layer

---

## DD-006: Multi-split over Fixed Layout (2026-03)

**Decision:** MultiSplitView thay vi kich thuoc co dinh.

**Reasons:**
- Different workflows need different space allocation
- Power users need maximum stage space
- Knowledge tray needs to be optional

**Implementation:** T:/hace/partners/claude/avs/uni-surface/lib/components/layout/multi_split_view.dart

---

## DD-007: KnowledgeParticle as First-Class Citizen (2026-03)

**Decision:** Drag & Drop engine built around KnowledgeParticle model.

**Reasons:**
- SKB/SDB records are the core data unit of Cosda
- Physical manipulation metaphor ("bàn cờ thực tại")
- ASC weight provides natural authority threshold

---

## DD-008: ResponsiveSurface Breakpoints (2026-03)

**Decision:** 3 breakpoints: compact/medium/expanded.

**Reasons:**
- Matches real device categories (phone/laptop/desktop)
- Avoids over-engineering (5+ breakpoints = complexity)
- Aligns with SurfaceLayout.fromWidth() simplicity