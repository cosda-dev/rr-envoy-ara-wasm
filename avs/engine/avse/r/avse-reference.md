# AVSE — Quick Reference

> ha:/k/engine/me/avse/ | Era 5 | CSA | 2026-03-21

---

## What is AVSE?

```
AVSE = Authority Visual Surface Engine (Macro Engine)

ARS  = execute surface intent (the "how")
AVSE = govern + route + orchestrate surface (the "who/when/why")

Position: Surface -> AVSE -> ARS -> NKC -> DAGE -> Refine
```

---

## AVSE vs ARS

| Aspect | ARS (Runtime) | AVSE (Engine) |
|--------|--------------|---------------|
| Layer | Execution | ME (Macro Engine) |
| Role | How to execute | Who can, when, why |
| Authority | authority_weight check | ACM policy gate |
| Inputs | ArsRequest | AVSEInput (4 variants) |
| Evidence | surface.mount | avse.execution |
| Multi-agent | No | Yes (BatchIntent) |

---

## AVSEInput Variants

| Variant | Use | Auth required |
|---------|-----|--------------|
| SurfaceIntent(string) | Normal surface mount | any |
| BatchIntent(Vec<string>) | Parallel ops (max 8) | any |
| PluginHotLoad(AsoBundle) | Install .aso at runtime | weight >= 0.5 |
| PolicyCheck(string) | NKC rule check | any |

---

## FFI Entry Points

```c
// Main call
char* avse_handle_intent(const char* intent, const char* actor) -> char*

// Cleanup
void  avse_free(char* ptr)

// Version
const char* avse_version() -> "avse-v1"
```

---

## NKC: AVSE-001..008

See: `c/avse-canon.ail`

## Pipeline: input -> acm_gate -> route -> execute -> dage_emit -> output
