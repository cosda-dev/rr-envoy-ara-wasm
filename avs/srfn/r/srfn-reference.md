# S-RFN — Quick Reference

> T:/hace/.know/avs/srfn/ | Era 5 | CSA | 2026-03-21

---

## RSN → SRFN Decision

```
RSN (routing string) = WRONG layer
SRFN (Authority-bound address) = CORRECT

SRFN = Surface RFN:
  - Resolvable via QIDE
  - Authority-checked via ACM
  - Semantic-validated via SIE
  - Evidence-emitted via DAGE
```

---

## SRFN Format

```
avs.<partner>.<module>.<node>.<region>.<action>
avs.hace.surface.navbar.reg.nav.authority_display
avs.trae.forge.editor.reg.side.p.weld_tool
avs.core.authority.overlay.reg.overlay.enforce
```

---

## Regions

| Region | Auth Level | Owner | Partner Override |
|--------|-----------|-------|----------------|
| reg.nav | 80 | system://hace | ❌ |
| reg.side.p | 50 | partner | ✅ (scoped) |
| reg.side.s | 40 | module | ✅ |
| reg.main | 30 | atom | ✅ |
| reg.dock | 70 | system://hace | ✅ (limited) |
| reg.overlay | 100 | royal | ❌ NEVER |

---

## Collision (authority_weight > namespace > priority > timestamp)

```
royal:   100
system:   80
partner:  50
user:     10
```

---

## Mount Pipeline

```
SRFN -> QIDE.resolve -> ACM.validate -> SIE.check -> best-select
     -> DAGE.emit('surface.mount') -> Flutter render
```

---

## Intent Compiler (ISTC)

| Confidence | Action |
|-----------|--------|
| >= 0.90 | auto-execute |
| >= 0.75 | show ConfirmDialog |
| < 0.75 | reject + disambiguation |

---

## Hace CLI Commands

```bash
hace intent 'mở weld tool ở sidebar trái'
hace voice --listen
hace surface mount avs.trae.forge.editor.reg.side.p.weld
hace surface focus avs.trae.forge.editor.reg.side.p.weld
```

---

## NKC Rules Summary

```
SRFN-001..008  (see c/srfn-canon.ail)
ISTC-001..007  (see c/srfn-intent-compiler.canon.ail)
```
