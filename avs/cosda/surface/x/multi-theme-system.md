# MULTI-THEME SYSTEM — Experiment

## Architecture

```
lib/themes/
├── theme_contract.dart    # Abstract class UniTheme
├── theme_factory.dart     # Device-aware resolver
├── cosda/                 # Default (Era 5, full effects)
│   ├── theme.dart
│   ├── palette.dart
│   └── components/        # Custom EnforceButton style, etc.
├── modern/                # Clean, reduced glow
│   └── theme.dart
├── lite/                  # Cat Lazy Tech — minimal effects
│   └── theme.dart
└── classic/               # Terminal-style, no blur
    └── theme.dart
```

## Theme Contract (Abstract)

```dart
abstract class UniTheme {
  // Required — semantic colors (NEVER change between themes)
  Color get hi;      // Always #00E5FF
  Color get policy;  // Always #7C4DFF
  Color get node;    // Always #00C853
  Color get system;  // Always #FFAB00

  // Variable — background/surface
  Color get background;
  Color get surface;
  Color get textPrimary;

  // Variable — effects
  double get glowIntensity;  // 0.0 (lite) to 1.0 (cosda)
  bool get enableScanLine;
  bool get enableOrbitAnimation;

  ThemeData toMaterialTheme();
}
```

## Auto Device Detection

```dart
UniTheme resolveTheme(double screenWidth) {
  if (screenWidth < 600)  return LiteTheme();      // phone
  if (screenWidth < 1200) return ModernTheme();     // tablet/laptop
  return CosdaThemeImpl();                           // desktop
}
```

## Hot Switch (Riverpod)

```dart
final themeProvider = StateProvider<UniTheme>((ref) => CosdaThemeImpl());

// Switch without restart:
ref.read(themeProvider.notifier).state = LiteTheme();
```

## Theme Variants

| Theme | Effects | Target |
|-------|---------|--------|
| cosda | Full glow, scan-line, orbit | Desktop power user |
| modern | Reduced glow, no scan | Standard laptop |
| lite | No glow, no animation | Weak device / Cat Lazy Tech |
| classic | Terminal mono, minimal | Old-school operators |