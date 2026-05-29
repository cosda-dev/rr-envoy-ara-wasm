# HACE CLI — Voice Intent + SRFN Runtime Reference

```yaml
header:
  id: AIL://hace.cli.voice.srfn.reference.v1
  intent: REFERENCE
  zone: r
  locale: vi-85
  author: CSA
  date: 2026-03-21
```

## Command Reference

### Voice / Intent

| Command | Syntax | Auth | Description |
|---------|--------|------|-------------|
| voice listen | `hace voice --listen` | L1+ | Activate STT, stream to ISTC |
| voice dry-run | `hace voice --dry-run` | L1+ | Show compiled intent, no execute |
| intent text | `hace intent '<text>'` | L1+ | Compile+execute NL intent |
| intent locale | `hace intent --locale vi-85 '<text>'` | L1+ | Force locale |

### Surface / SRFN

| Command | Syntax | Auth | Description |
|---------|--------|------|-------------|
| mount | `hace surface mount <srfn>` | L2+ | Mount SRFN node |
| focus | `hace surface focus <srfn>` | L1+ | Focus/expand node |
| state | `hace surface state <srfn> <action>` | L1+ | Apply state transition |
| list | `hace surface list --region <reg>` | L1+ | List mounted nodes |
| resolve | `hace surface resolve '<query>'` | L1+ | Show SRFN candidates |

---

## SRFN Quick Reference

```
Format: avs.<partner>.<module>.<node>.<region>.<action>

Key regions:
  reg.nav      Authority 80   system only
  reg.side.p   Authority 50   partner (scoped)
  reg.main     Authority 30   open
  reg.dock     Authority 70   system+partner
  reg.overlay  Authority 100  Royal ONLY
```

---

## ISTC Confidence Rules

```
>= 0.90  auto-execute
>= 0.75  show ConfirmDialog
 < 0.75  reject + disambiguation (top 3 shown)
```

---

## Vi-85 → Action Verb Map

```
mở / open     -> expand
đóng / close  -> collapse
chạy / run    -> run
focus         -> focus
chỉnh / edit  -> edit
ẩn / hide     -> collapse
hiện / show   -> expand
thực thi      -> run
enforce       -> enforce (L3+)
niêm phong    -> seal    (L4)
```

---

## Cross-references

```
Canon:         T:/hace/.know/avs/srfn/c/srfn-canon.ail
Intent Canon:  T:/hace/.know/avs/srfn/c/srfn-intent-compiler.canon.ail
Engineering:   T:/hace/.know/avs/srfn/e/srfn-mount-state-engineering.ail
CLI Core:      T:/hace/.know/topics/hace-cli/c/cli-core-v1.0.clo
i18n Engine:   T:/hace/.know/engine/me/i18n/c/i18n-engine.canon.ail
```
