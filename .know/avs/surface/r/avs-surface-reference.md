# AVS SURFACE — Quick Reference

> t:/hace/.know/avs/surface/
> Era 5 | CSA | v1.0.0 | 2026-03-21

---

## Layer Architecture (Top to Bottom)

```
LAYER              FILE LOCATION              FORMAT    STATUS
------             -------------              ------    ------
Visual             lib/components/**          .dart     BUILT
SRS Engine         lib/core/srs/**            .dart     BUILT
ASS Storage        public/manifests/**        .ail      BUILT
AEB Binding        lib/core/aeb/**            .dart     BUILT
XAEM Mesh          lib/core/xaem/**           .dart     BUILT
XVC Compiler       lib/core/xvc/**            .dart     PARTIAL
XRM Manager        lib/core/xrm/**            .dart     PARTIAL
```

---

## Knowledge Map

```
cosda/avs/surface/  <- Cosda branded — full spec (37+ files)
avs/surface/        <- THIS — cross-system integration
rosa/surface/       <- Rosa Node rendering spec
```

---

## All Canon Documents (cosda/avs/surface/c/)

| Canon File | Layer | Status |
|-----------|-------|--------|
| surface-core.canon.ail | Surface base | SEALED |
| layout-contract.canon.ail | UniShell topology | SEALED |
| authority-visualization.canon.ail | Color + DAGE | SEALED |
| fractal-invariance.canon.ail | F-rules | SEALED |
| drag-drop.canon.ail | DnD engine | SEALED |
| srs-macro-engine.canon.ail | SRS | SEALED |
| aso-packaging.canon.ail | .aso format | SEALED |
| ass-core.canon.ail | ASS layer | SEALED |
| **aeb-dim-astc.canon.ail** | **AEB binding** | **NEW** |
| **xaem.canon.ail** | **Execution mesh** | **NEW** |
| **xvc.canon.ail** | **Visual compiler** | **NEW** |
| **xrm.canon.ail** | **Runtime manager** | **NEW** |

---

## Invariants (Universal — All Surface Types)

```
1. 5 regions LOCKED (header/leftbar/stage/bottombar/overlay)
2. Semantic colors NEVER change (hi=#00E5FF etc.)
3. Surface is PURE VIEW — no direct engine call
4. SurfaceRuntime is SINGLE GATE — all events pass through
5. Authority ALWAYS visible (QID + level badge)
6. DAGE pipeline SEQUENTIAL — stage N requires N-1 success
7. Every AEB trigger requires ASTC validation
8. Every XAEM edge requires guard
9. XRM SDM commit mandatory on every execution
```

---

## Key Files to Build (Dart)

```
lib/core/aeb/
  aeb_resolver.dart      <- AEB Resolver + DimResolver + AstcValidator
lib/core/xaem/
  xaem_graph.dart        <- MeshRegistry + MeshExecutor
  rax_dispatcher.dart    <- ShardRouter + TeleportEngine
lib/core/xvc/
  xvc_compiler.dart      <- Parser + Validator + Optimizer + Emitter
  cosda_xvc_canvas.dart  <- Visual canvas Flutter widget
lib/core/xrm/
  xrm.dart               <- Scheduler + AuthorityGuard + ShardRouter
  sdm_client.dart        <- State + log + snapshot binding
```

---

## Execution Reality Fabric (Complete)

```
User Interaction
  -> ASO (UI)
    -> ASP (asset)
      -> AEB (DIM + ASTC)
        -> XAEM Mesh (graph propagation)
          -> XRM (schedule + shard)
            -> AXE (rust/wasm/python/node)
              -> SDM (state/log/snapshot)
                -> UI update + Poly Ledger
```