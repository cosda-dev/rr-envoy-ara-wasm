# COMPONENT GUIDELINES — Surface Factory

## Naming Convention

```
cosda_{component}.dart    # Main component
_{PrivateWidget}          # Private sub-widgets (underscore prefix)
```

## Component Checklist

Before creating a new component, verify:
- [ ] Is it in the component-registry.ail?
- [ ] Does it need authority_aware = true?
- [ ] Does it use CosdaTheme tokens (never raw hex)?
- [ ] Does it use CosdaGlow for shadows (never raw BoxShadow)?
- [ ] Does it respect CosdaTokens.spacing/radius/motion?
- [ ] Is it animation-ready (SingleTickerProviderStateMixin if needed)?

## Authority-Aware Components

Components with `authority_aware: true` must:
1. Accept `AuthorityLevel currentLevel` or read from `authorityProvider`
2. Disable/lock themselves when authority is insufficient
3. Show lock icon when canDrag/canExecute = false
4. Never bypass SurfaceRuntime

## Theme-Aware Components

- NEVER hardcode colors. Always use `CosdaTheme.xxx`
- NEVER hardcode spacing. Always use `CosdaTokens.spacingX`
- Animation durations from `CosdaTheme.transition` / `CosdaTokens.executionPulseDuration`

## Drop Zone Rules

```dart
// Good
KnowledgeDropZone(
  zoneId: DropZoneId.stage,
  canAccept: (p) => p.ascWeight >= 0.5 || currentLevel == AuthorityLevel.hi,
  onAccept: _handleDrop,
  child: stageWidget,
)

// Bad — no authority check
DragTarget<KnowledgeParticle>(
  onAccept: (p) => doSomething(p),  // missing authority gate
  ...
)
```

## Animation Patterns

```dart
// Standard pulse (for running states)
AnimationController _pulse = AnimationController(
  vsync: this,
  duration: CosdaTheme.executionPulse,
)..repeat(reverse: true);

// Glow application
boxShadow: isActive
    ? CosdaGlow.pulse(color, _pulseAnim.value)
    : CosdaGlow.none(),
```

## Responsive Component Sizing

```dart
// Use SurfaceLayout from ResponsiveSurface
LayoutBuilder(builder: (context, constraints) {
  final layout = SurfaceLayout.fromWidth(constraints.maxWidth);
  final nodeSize = layout.timelineNodeSize.toDouble();
  // ...
})
```