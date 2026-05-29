# PERFORMANCE RULES — Surface Factory

## Target Metrics

| Metric | Target | Notes |
|--------|--------|-------|
| A-QPI execution | < 1ms | Shown in bottombar |
| Frame render | < 16ms (60fps) | Optimize animations |
| Cold start | < 2s | Minimize initState work |
| Hot restart | < 500ms | Providers must be lightweight |

## Animation Rules

1. Use `AnimationController.repeat(reverse: true)` for pulse effects
2. Wrap AnimatedBuilder to avoid rebuilding full widget tree
3. Dispose all AnimationControllers in `dispose()`
4. Use `AnimatedContainer` for simple property transitions

```dart
// Good — only the animated part rebuilds
AnimatedBuilder(
  animation: _pulseAnim,
  builder: (_, child) => Container(
    boxShadow: CosdaGlow.pulse(color, _pulseAnim.value)),
  child: expensiveWidget,  // built once
)
```

## State Management

1. Keep provider state minimal — no large objects
2. Use `ref.read()` for one-time actions, `ref.watch()` for reactive UI
3. `pipelineStateProvider` is derived — never store PipelineState directly
4. `layoutProvider` only stores doubles + bools — no widget state

## CustomPainter (NodeMap / Edges)

```dart
@override
bool shouldRepaint(_EdgePainter old) =>
    old.pulseValue != pulseValue;  // Only repaint when animation changes
```

## ListView Optimization

```dart
// Use separated constructor for long lists
ListView.separated(
  itemCount: particles.length,
  separatorBuilder: (_, __) => const SizedBox(height: 4),
  itemBuilder: (_, i) => ParticleCard(...),
)
```

## Memory Leak Prevention

- [ ] All AnimationControllers disposed
- [ ] All ScrollControllers disposed  
- [ ] All TextEditingControllers disposed
- [ ] No closures capturing `context` across async gaps