# ASS IMPLEMENTATION GUIDE — Asset Surface Storage

> Era 5 | CSA | v1.0.0

---

## AssetNode Model (Dart)

```dart
class AssetNode {
  final String id;
  final String path;
  final String type;       // image | style | script | font | audio | video
  final double authority;  // 0.0 = public, 1.0 = HI-only
  final String source;     // t:/ | ha:/ | ho:/
  final bool   cacheable;
  final bool   override;   // ha:/ overrides t:/
  final String? vibe;      // aura sound binding

  const AssetNode({
    required this.id, required this.path, required this.type,
    this.authority = 0.0, required this.source,
    this.cacheable = true, this.override = false, this.vibe,
  });

  factory AssetNode.from(Map<String, dynamic> json) => AssetNode(
    id:        json['id'],
    path:      json['path'],
    type:      json['type'],
    authority: (json['authority'] ?? 0.0).toDouble(),
    source:    json['source'] ?? 't:/',
    cacheable: json['cacheable'] ?? true,
    override:  json['override'] ?? false,
    vibe:      json['vibe'],
  );
}
```

---

## AssetResolver (Core)

```dart
// lib/core/assets/asset_resolver.dart
class AssetResolver {
  final Map<String, AssetNode> _registry = {};
  double _currentAuthority = 0.0;

  // Load manifest from assets.manifest.ail (parsed YAML/JSON)
  Future<void> loadManifest(Map<String, dynamic> manifest) async {
    for (var item in (manifest['assets'] as List)) {
      final node = AssetNode.from(item as Map<String, dynamic>);
      _registry[node.id] = node;
    }
  }

  // Set current user authority (from AuthorityContext)
  void setAuthority(double level) => _currentAuthority = level;

  // Resolve: returns path string ready for Flutter/Web use
  String resolve(String id) {
    final asset = _registry[id];
    if (asset == null) throw AssetNotFoundException(id);

    // Authority gate
    if (_currentAuthority < asset.authority) {
      throw AssetUnauthorizedException(id, asset.authority);
    }

    return _resolvePath(asset);
  }

  // Resolve with fallback (returns null instead of throwing)
  String? tryResolve(String id) {
    try { return resolve(id); }
    catch (_) { return null; }
  }

  // Multi-source priority: ha:/ > ho:/ > t:/
  String _resolvePath(AssetNode a) {
    if (a.override)          return 'ha_cache/${a.path}';
    if (a.source == 'ho:/') return 'cache/${a.path}';
    return 'assets/${a.path}';  // t:/ fallback
  }

  // Get all assets by type
  List<AssetNode> byType(String type) =>
      _registry.values.where((a) => a.type == type).toList();

  // Get all vibe-audio assets
  List<AssetNode> get vibeAssets =>
      _registry.values.where((a) => a.vibe != null).toList();
}

class AssetNotFoundException extends Exception {
  AssetNotFoundException(String id) : super('ASP not found: $id');
}
class AssetUnauthorizedException extends Exception {
  AssetUnauthorizedException(String id, double req)
      : super('ASP $id requires ASC >= $req');
}
```

---

## Usage Patterns

### 1. Flutter Image

```dart
// lib/components/xxx/cosda_xxx.dart
final resolver = ref.read(assetResolverProvider);

Image.asset(resolver.resolve("img.logo.core"))
Image.asset(resolver.resolve("img.cosda.avatar"))
```

### 2. Theme CSS Injection (Web Surface)

```dart
final cssPath = resolver.resolve("theme.modern.css");
injectCss(cssPath);  // web bridge: window.loadCss(path)
```

### 3. Aura Sound (Marda-ready)

```dart
final soundPath = resolver.resolve("aura.enforce.sound");
AudioPlayer().play(AssetSource(soundPath));

// Or via AuraSoundSwapper:
AuraSoundSwapper().play("enforce", focusIntensity: 0.9);
```

### 4. Font Loading

```dart
// In pubspec.yaml (t:/ fonts)
flutter:
  fonts:
    - family: CanonSans
      fonts:
        - asset: assets/fonts/canon-sans.woff2
    - family: JetBrainsMono
      fonts:
        - asset: assets/fonts/jetbrains-mono.woff2
```

### 5. Marda Thumbnail

```dart
// Preview ASO thumbnail before ingest
final thumb = resolver.tryResolve("thumb.marda.preview");
if (thumb != null) Image.asset(thumb);
```

---

## Riverpod Provider

```dart
// lib/providers/asset_provider.dart
final assetResolverProvider = Provider<AssetResolver>((ref) {
  final resolver = AssetResolver();
  final authority = ref.watch(authorityProvider);
  resolver.setAuthority(_mapAuthorityLevel(authority.level));
  return resolver;
});

double _mapAuthorityLevel(AuthorityLevel level) {
  switch (level) {
    case AuthorityLevel.hi:     return 1.0;
    case AuthorityLevel.policy: return 0.7;
    case AuthorityLevel.node:   return 0.5;
    case AuthorityLevel.system: return 0.3;
    case AuthorityLevel.none:   return 0.0;
  }
}
```

---

## Hot-Swap Watcher

```dart
// lib/core/assets/asset_watcher.dart
class AssetWatcher {
  final List<String> watchPaths = [
    't:/hace/avs/public/',
    'ha:/partners/t3c/avs/public/',
    'local_cache/ho/assets/',  // ar-teleport cache
  ];

  void start(VoidCallback onManifestChanged) {
    for (final path in watchPaths) {
      // DirectoryWatcher watches for file changes
      DirectoryWatcher(path).events.listen((event) {
        if (event.path.contains('assets.manifest')) {
          onManifestChanged();
        }
      });
    }
  }
}

// In provider: reload manifest on change
AssetWatcher().start(() {
  ref.invalidate(assetResolverProvider);
});
```

---

## File Naming Convention

```
images/   {scope}.{name}.{variant}.{ext}
          cosda.logo.dark.svg
          cosda.logo.light.svg
          marda.thumb.aso-modern.png

styles/   {scope}.{name}.css
          cosda.tokens.css
          modern.theme.css

fonts/    {family}-{weight}.woff2
          canon-sans-regular.woff2
          jetbrains-mono-bold.woff2

media/    {vibe}.{name}.{ext}
          interaction.click.wav
          enforce.activate.wav
          ambient.background.mp3

scripts/  {function}.{platform}.js
          theme.web.js
          hook-adapter.web.js
```