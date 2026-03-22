# AVS SURFACE — Developer Integration Guide

> How to use AVS Surface from different system contexts

---

## 1. Cosda Context (full features)

```dart
// Seed authority
ref.read(authorityProvider.notifier).setAuthority(AuthorityContext(
  qid: 'ha://vn.hcm.cosda.demo',
  level: AuthorityLevel.hi,
));

// Launch full surface
runApp(ProviderScope(child: UniSurfaceApp()));
```

---

## 2. Rosa Node Context (compact)

```dart
// Rosa uses node-level authority
ref.read(authorityProvider.notifier).setAuthority(AuthorityContext(
  qid: 'ha://vn.hcm.rosa.node-1',
  level: AuthorityLevel.node,
  permissions: {'node_map': true, 'console': true},
));

// Compact layout (no allia, no scan-line)
runApp(ProviderScope(child: RosaNodeApp()));
```

---

## 3. XAEM Graph (from XVC compile)

```dart
// Compile canvas to graph
final result = XvcCompiler().compile(canvasJson);
ref.read(xaemGraphProvider.notifier).state =
    XaemGraph.fromCanvas(result.xaemGraph);

// Start execution
ref.read(xaemGraphProvider)!.start("entry.node.id", signal);
```

---

## 4. AEB Trigger (from asset event)

```dart
// Register asset binding
assetRegistry.bind(
  assetId: "video.analyze",
  axeId:   "axe.cv.detect",
  trigger: "on_play",
  astc: Astc(authority: AstcAuthority(minWeight: 0.6)),
);

// Trigger on event
onVideoPlay(() {
  aebResolver.execute("video.analyze", currentSignal);
});
```

---

## 5. XRM Safe Execute

```dart
final node = GraphNode(
  id:              "axe.heavy.task",
  axeId:           "axe.ml.classify",
  authorityWeight: ref.read(authorityProvider).level == AuthorityLevel.hi ? 1.0 : 0.6,
  hints:           ["heavy_compute"],  // -> ho:/cluster shard
);

final result = await ref.read(xrmProvider).safeExecute(node);
```

---

## Cross-Reference: cosda/avs/surface/

Full implementation details at:
- `c/` — all canon specs (12+ files)
- `d/` — Flutter patterns + guidelines
- `e/` — Engineering specs (adapters, DAGE, AEB, XAEM, XVC, XRM)
- `r/` — Component registry + design tokens