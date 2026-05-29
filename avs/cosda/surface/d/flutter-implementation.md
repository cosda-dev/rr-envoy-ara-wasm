# SURFACE FACTORY — Flutter Implementation Guide

> Era 5 | CSA | v3.0.0

---

## Quick Start

```bash
# Clone and run
cd T:/hace/partners/claude/avs/uni-surface
flutter pub get
flutter run -d windows
```

---

## Architecture Overview

```
lib/
├── core/
│   ├── layout/
│   │   ├── uni_shell.dart       # Legacy 5-region (v1)
│   │   ├── uni_shell_v3.dart    # Current (v3) — Responsive + DnD
│   │   └── uni_scaffold.dart    # Simple scaffold
│   └── runtime/
│       └── surface_runtime.dart # Authority gate
├── components/
│   ├── layout/
│   │   ├── multi_split_view.dart    # Resizable splits
│   │   └── responsive_shell.dart   # Breakpoint logic
│   ├── drag_drop/
│   │   └── drag_drop_engine.dart   # Particles + DropZones
│   ├── header/
│   │   └── cosda_navbar.dart       # 2-row: tabs + authority
│   ├── leftbar/
│   │   ├── cosda_activity_bar.dart # 44px icon strip
│   │   └── cosda_leftbar.dart      # Workspace tree
│   ├── timeline/
│   │   └── cosda_timeline.dart     # DAGE execution trace
│   ├── node_map/
│   │   └── cosda_node_map.dart     # CAEM trust graph
│   ├── receptor/
│   │   └── cosda_receptor.dart     # AI vision + heatmap
│   ├── console/
│   │   └── cosda_console.dart      # Command + log
│   ├── stage/
│   │   ├── cosda_allia_talks.dart  # HIA chat panel
│   │   └── cosda_content_card.dart # Info card
│   └── bottombar/
│       └── cosda_bottombar.dart    # Metrics bar
├── overlays/
│   ├── enforce_button.dart    # Authority-gated action
│   ├── alert_overlay.dart     # HI approval gate
│   └── aura_widget.dart       # Orbiting HIA avatar
├── models/
│   ├── authority.dart         # AuthorityContext, AuthorityLevel
│   ├── execution.dart         # ExecutionStage, PipelineState
│   └── node.dart              # SurfaceNode, NodeEdge, TrustLevel
├── providers/ (Riverpod)
│   ├── authority_provider.dart
│   ├── execution_provider.dart
│   ├── node_provider.dart
│   └── layout_provider.dart   # LayoutSizes (leftbar/allia widths)
├── theme/
│   ├── cosda_tokens.dart      # All design tokens (const)
│   ├── cosda_theme.dart       # MaterialTheme binding
│   └── cosda_glow.dart        # BoxShadow glow system
└── main.dart                  # Entry point
```

---

## Key Patterns

### 1. Authority Check Before Render

```dart
// SurfaceRuntime gate — always check before rendering sensitive UI
final runtime = SurfaceRuntime(authority: ctx, events: events);
if (runtime.canRender('console')) {
  // show console
}
if (runtime.canExecute('enforce')) {
  // show enforce button
}
```

### 2. Drag & Drop — Wrapping a Particle

```dart
DraggableParticle(
  particle: KnowledgeParticle(
    id: 'k001', label: 'NKC Rules', path: '/.know/nkc',
    type: ParticleType.rule, ascWeight: 0.95,
    requiredLevel: AuthorityLevel.policy,
  ),
  currentLevel: AuthorityLevel.hi,
  child: ParticleCard(particle: p, currentLevel: auth),
)
```

### 3. Drop Zone — Accepting Particles

```dart
KnowledgeDropZone(
  zoneId: DropZoneId.enforce,
  onAccept: (particle, zone) {
    // Execute teleport: particle.path -> QPVM
    executionProvider.simulatePipeline();
  },
  child: EnforceButton(currentLevel: auth.level),
)
```

### 4. Responsive Layout

```dart
ResponsiveSurface(
  builder: (context, layout) {
    // layout.breakpoint: compact / medium / expanded
    // layout.leftbarWidth: 0 / 180 / 220
    // layout.showAllia: false / false / true
    return UniShellV3(...);
  },
)
```

### 5. Resizable Splits

```dart
MultiSplitView(
  leading: leftbarWidget,
  center: stageWidget,
  trailing: alliaPanel,
  initialLeadingWidth: 220,
  initialTrailingWidth: 300,
  showTrailing: layout.showAllia,
  minPaneWidth: 120,
)
```

---

## Provider Reference

| Provider | Type | Methods |
|----------|------|---------|
| authorityProvider | NotifierProvider\<AuthorityContext\> | setAuthority, grantPermission |
| executionProvider | NotifierProvider\<List\<ExecutionEvent\>\> | push, reset, simulatePipeline |
| pipelineStateProvider | Provider\<PipelineState\> | (derived) |
| nodeMapProvider | NotifierProvider\<List\<SurfaceNode\>\> | setActive, updateTrust |
| nodeEdgesProvider | Provider\<List\<NodeEdge\>\> | (static) |
| layoutProvider | NotifierProvider\<LayoutSizes\> | setLeftbarWidth, toggleAllia, toggleTray |

---

## Design Token Reference

```dart
// Colors
CosdaTheme.hi        // #00E5FF — Human Authority
CosdaTheme.policy    // #7C4DFF — Policy/NKC
CosdaTheme.node      // #00C853 — Node Authority
CosdaTheme.system    // #FFAB00 — System/Coda
CosdaTheme.bgPrimary // #0A0F1C — deep space background

// Glow
CosdaGlow.hi(intensity: 0.5)          // BoxShadow list
CosdaGlow.pulse(color, animValue)      // Animated glow

// Tokens
CosdaTokens.spacing4  // 16.0
CosdaTokens.radius    // 8.0
CosdaTokens.transitionDuration  // 120ms
```