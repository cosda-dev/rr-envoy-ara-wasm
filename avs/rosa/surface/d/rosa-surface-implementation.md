# ROSA SURFACE — Implementation Guide

> Rosa Node | Local-first | Era 5 Compact

---

## Bootstrap (Rosa Node App)

```dart
// ha:/rosa/surface/lib/main_rosa.dart
void main() {
  runApp(ProviderScope(child: RosaNodeApp()));
}

class RosaNodeApp extends ConsumerWidget {
  @override
  Widget build(BuildContext context, WidgetRef ref) {
    // Seed Rosa authority from local identity file
    final qid = RosaIdentity.load().qid;
    ref.read(authorityProvider.notifier).setAuthority(AuthorityContext(
      qid:   qid,
      level: AuthorityLevel.node,
      permissions: {
        'node_map': true, 'console': true,
        'knowledge': true, 'allia': true,
      },
    ));

    return MaterialApp(
      theme: CosdaTheme.dark,  // same theme, compact mode
      home: RosaShell(),
    );
  }
}
```

---

## RosaShell (Compact UniShellV3)

```dart
// Same UniShellV3 but with compact defaults
UniShellV3(
  alliaPanelWidth: 260,      // smaller than Cosda (300)
  // leftbar built with RosaWorkspaceTree
  leftbarBuilder: (layout) => CosdaLeftbar(
    items: RosaWorkspaceTree.fromLocalFilesystem(),
    width: layout.leftbarWidth,  // 180 on medium
  ),
  stage: Column(children: [
    CosdaTimeline(state: pipeline, compact: true),  // always compact
    Expanded(child: CosdaNodeMap(nodes: nodes, edges: edges)),
  ]),
)
```

---

## Rosa Workspace Tree

```dart
// Maps local filesystem to leftbar
class RosaWorkspaceTree {
  static List<LeftbarItem> fromLocalFilesystem() {
    return [
      LeftbarItem(id: '.know',  label: '.know',  icon: Icons.auto_stories,
        children: _scanDir('ha:/.know')),
      LeftbarItem(id: 'engine', label: 'engine', icon: Icons.electric_bolt),
      LeftbarItem(id: 'rosa',   label: 'rosa',   icon: Icons.person,
        children: _scanDir('ha:/rosa')),
    ];
  }

  static List<LeftbarItem> _scanDir(String path) {
    // Uses Rosa filesystem adapter (ar-teleport sync)
    return RosaFilesystemAdapter.listTopLevel(path)
        .map((dir) => LeftbarItem(id: dir.path, label: dir.name,
            icon: Icons.folder_outlined, depth: 1))
        .toList();
  }
}
```

---

## Rosa AEB (Local Execution)

```dart
// Rosa AEB routes heavy compute to ho:/ automatically
class RosaAebResolver extends AebResolver {
  @override
  Future<dynamic> execute(String assetId, SurfaceSignal signal) async {
    // Rosa-specific: check local AXE first, cloud fallback
    try {
      return await localAxe.dispatch(assetId, signal.payload);
    } catch (e) {
      // Fallback: teleport to ho:/ shard
      return await teleport.dispatch(assetId, Shard.hoDefault);
    }
  }
}
```

---

## Rosa SDM Commit

```dart
// Rosa commits locally first, then syncs to cloud
class RosaSdmClient extends SdmClient {
  @override
  void commit(String nodeId, dynamic result) {
    _localStore.write(nodeId, result);    // ha:/rosa/sdm/
    _arTeleport.queue(nodeId, result);    // async: sync to ho:/
  }
}
```

---

## Cross-reference

Full surface implementation: `t:/hace/partners/claude/avs/uni-surface/`
Full canon: `t:/hace/.know/cosda/avs/surface/c/`