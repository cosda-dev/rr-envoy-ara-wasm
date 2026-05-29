# THEME HOT-SWAPPER — Engineering Spec

> Source: uni-surface-clean.txt

## Architecture

```
Watcher Layer   -> detect file changes at t:/ ha:/ ho:/
Parser Layer    -> convert file (Dart/YAML/JSON) -> ASO-Theme particle
Injection Layer -> push new theme to ThemeProvider (Riverpod)
Result          -> Surface "lột xác" in < 100ms
```

## ThemeRegistry (Buffer)

```dart
class ThemeRegistry {
  static final Map<String, CosdaTheme> _loadedThemes = {};

  static void register(CosdaTheme theme) {
    _loadedThemes[theme.themeId] = theme;
  }

  static CosdaTheme? get(String id) => _loadedThemes[id];
}
```

## Hot-Swapper Service (DirectoryWatcher)

```dart
class ThemeHotSwapper {
  final List<String> watchPaths = [
    't:/hace/avs/themes/',
    'ha:/partners/t3c/avs/themes/',
    'local_cache/ho/themes/',  // ar-teleport sync folder
  ];

  void start(Function(String) onThemeChanged) {
    for (var path in watchPaths) {
      final watcher = DirectoryWatcher(path);
      watcher.events.listen((event) {
        if (event.path.endsWith('theme.dart') || event.path.endsWith('.ail')) {
          final themeId = _extractThemeId(event.path);
          onThemeChanged(themeId);
        }
      });
    }
  }

  String _extractThemeId(String path) =>
      path.split('/').reversed.elementAt(1);
}
```

## Riverpod Binding

```dart
final themeProvider = StateNotifierProvider<ThemeNotifier, CosdaTheme>((ref) {
  return ThemeNotifier();
});

class ThemeNotifier extends StateNotifier<CosdaTheme> {
  ThemeNotifier() : super(DefaultCosdaTheme()) {
    ThemeHotSwapper().start((newThemeId) => swap(newThemeId));
  }

  void swap(String id) {
    final newTheme = ThemeRegistry.get(id);
    if (newTheme != null) state = newTheme;  // Riverpod auto-rebuilds UI
  }
}
```

## Distributed Theme Locations

```yaml
locations:
  core:
    path: "t:/hace/avs/themes/core"
    type: hard-coded (Dart classes)
    priority: 3 (fallback)

  cloud:
    path: "ho:/cosda/themes/cosda"
    type: dynamic JSON (design-tokens.json)
    sync: ar-teleport -> local_cache/ho/themes/
    priority: 2

  partner:
    path: "ha:/partners/t3c/avs/themes/modern/"
    type: Dart class (ModernTheme implements CosdaTheme, CoreTheme)
    priority: 1 (override)
```

## ModernTheme Correct Implementation

```dart
abstract class CoreTheme {
  ThemeData get toFlutterTheme;
}

abstract class CosdaTheme {
  Color  get hiPulse;        // semantic — must stay cyan-family
  double get glowIntensity;  // 0.0 (lite) to 1.0 (cosda)
}

// Correct (SRS-compliant):
class ModernTheme implements CosdaTheme, CoreTheme {
  String get themeId => "modern";

  Map<String, dynamic> get layoutProfiles => {
    "default": {"leftRatio": 0.22},
    "focus":   {"leftRatio": 0.15},
  };

  @override Color  get hiPulse       => const Color(0xFF00ADFF);
  @override double get glowIntensity => 0.5;

  @override
  ThemeData get toFlutterTheme => ThemeData(
    brightness: Brightness.dark,
    scaffoldBackgroundColor: const Color(0xFF121212),
  );
}
// NOTE: implements A, B (not "implements A implements B")
```

## Auto Device Detection

```dart
UniTheme resolveTheme(double screenWidth) {
  if (screenWidth < 600)  return LiteTheme();     // phone
  if (screenWidth < 1200) return ModernTheme();    // tablet/laptop
  return CosdaThemeImpl();                          // desktop
}
```