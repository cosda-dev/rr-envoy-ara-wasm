# SURFACE FACTORY — Component Registry v3

> Registry chinh thuc. Tra cuu truoc khi tao component moi.
> Last updated: 2026-03-21 | CSA

---

## Layout

| Component | File | Authority-aware | Animation |
|-----------|------|-----------------|-----------|
| UniShellV3 | core/layout/uni_shell_v3.dart | YES (via providers) | No |
| UniShell | core/layout/uni_shell.dart | NO (legacy) | No |
| UniScaffold | core/layout/uni_scaffold.dart | NO | No |
| MultiSplitView | components/layout/multi_split_view.dart | No | YES (handle) |
| HorizontalSplit | components/layout/multi_split_view.dart | No | YES |
| VerticalSplit | components/layout/multi_split_view.dart | No | YES |
| ResponsiveSurface | components/layout/responsive_shell.dart | No | No |
| LeftbarDrawer | components/layout/responsive_shell.dart | No | No |

## Header

| Component | File | Authority-aware | Props |
|-----------|------|-----------------|-------|
| CosdaNavbar | components/header/cosda_navbar.dart | YES | qid, tabs, activeTabId, authorityLevel |
| CosdaHeader | components/header/cosda_header.dart | YES | qid, connectionStatus, authorityLevel |

## Leftbar

| Component | File | Props |
|-----------|------|-------|
| CosdaActivityBar | components/leftbar/cosda_activity_bar.dart | activeId, onSelect |
| CosdaLeftbar | components/leftbar/cosda_leftbar.dart | items, activeId, onSelect, width |

## Stage Components

| Component | File | Authority-aware | Animation |
|-----------|------|-----------------|-----------|
| CosdaTimeline | components/timeline/cosda_timeline.dart | YES | YES (pulse) |
| CosdaNodeMap | components/node_map/cosda_node_map.dart | YES | YES (edge dot, pulse) |
| CosdaReceptor | components/receptor/cosda_receptor.dart | No | YES (scan-line) |
| CosdaConsole | components/console/cosda_console.dart | YES | No |
| CosdaAlliaTalks | components/stage/cosda_allia_talks.dart | YES | YES (typing dots) |
| CosdaContentCard | components/stage/cosda_content_card.dart | No | No |
| CosdaBottomBar | components/bottombar/cosda_bottombar.dart | No | No |

## Overlays

| Component | File | Authority-aware | Animation |
|-----------|------|-----------------|-----------|
| EnforceButton | overlays/enforce_button.dart | YES | YES (pulse glow) |
| AlertOverlay | overlays/alert_overlay.dart | YES | No |
| AuraWidget | overlays/aura_widget.dart | No | YES (orbit) |

## Drag & Drop

| Component | File | Props |
|-----------|------|-------|
| DraggableParticle | components/drag_drop/drag_drop_engine.dart | particle, currentLevel, child |
| KnowledgeDropZone | components/drag_drop/drag_drop_engine.dart | zoneId, canAccept, onAccept, child |
| ParticleCard | components/drag_drop/drag_drop_engine.dart | particle, currentLevel, compact |
| KnowledgeTray | components/drag_drop/drag_drop_engine.dart | particles, currentLevel, onDrop |

## Providers

| Provider | Type | Methods |
|----------|------|---------|
| authorityProvider | Notifier<AuthorityContext> | setAuthority, grantPermission |
| executionProvider | Notifier<List<ExecutionEvent>> | push, reset, simulatePipeline |
| pipelineStateProvider | Provider<PipelineState> | (derived) |
| nodeMapProvider | Notifier<List<SurfaceNode>> | setActive, updateTrust |
| nodeEdgesProvider | Provider<List<NodeEdge>> | (static) |
| layoutProvider | Notifier<LayoutSizes> | setLeftbarWidth, toggleAllia, toggleTray |