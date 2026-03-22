# ROSA SURFACE — Quick Reference

> t:/hace/.know/rosa/surface/

---

## Rosa vs Cosda Surface

| Feature | Rosa Surface | Cosda Surface |
|---------|-------------|---------------|
| Platform | ha:/ local node | t:/ + ho:/ + ha:/ |
| Authority | node (default) | hi (full) |
| Timeline | compact (22px) | full (36px) |
| Scan-line | disabled | enabled |
| Orbit aura | reduced | full |
| SDM | local-first | cloud-first |
| Marda | disabled | enabled |
| Stage default | node_map | content card |
| AXE | local Rust+Wasm | full multi-runtime |
| Allia | local HIA | cloud+local HIA |

---

## Rosa Files Structure

```
ha:/rosa/surface/            <- Rosa surface runtime
  lib/
    main_rosa.dart           <- Rosa entry point
    rosa_shell.dart          <- Compact UniShellV3
    components/
      rosa_node_card.dart    <- Node identity widget
      rosa_workspace_tree.dart <- Local filesystem mapper
      rosa_execution_log.dart  <- Local SDM viewer
      rosa_ant_tube_status.dart <- Bottombar Ant Tube metric
    adapters/
      rosa_filesystem_adapter.dart <- ha:/ directory scan
      rosa_sdm_client.dart         <- Local-first SDM
      rosa_aeb_resolver.dart       <- Local AXE routing
```

---

## Canon location

`t:/hace/.know/rosa/surface/c/rosa-surface.canon.ail`
`t:/hace/.know/cosda/avs/surface/` — full spec