# AVS Partner Onboarding — 30 minutes to first widget

```yaml
header:
  id: AVS://partner.onboarding.v1
  intent: PARTNER_GUIDE
  status: ACTIVE
  locale: vi-85
  author: CSA
  date: 2026-03-21
```

## Prerequisites

```bash
# Rust (for AVSE engine)
rustup default stable

# Flutter desktop
flutter config --enable-windows-desktop
flutter pub get  # in ha:/e/hace/avs/
```

---

## Step 1 — Register your namespace (5 min)

Add to `ha:/k/avs/srfn/c/srfn-canon.ail` under `regions.reg.side.p`:

```yaml
# Your partner namespace (replace <id> with your partner ID)
allowed_namespaces: ["avs.<id>.*"]
```

Register your SRFN nodes in `SrfnResolver::register_defaults()`:

```rust
// ha:/e/rr/me/avse/src/engine.rs — inside SrfnResolver
r.register(SurfaceNodeMeta {
    srfn:           "avs.<id>.tools.reg.side.p.my_tool".into(),
    component:      "MyPartnerTool".into(),
    region:         "reg.side.p".into(),
    namespace:      "avs.<id>.*".into(),
    authority_level: 50,   // partner level
});
```

---

## Step 2 — Create i18n bundle (5 min)

Copy `ha:/k/avs/i18n/partner-template.ail` → `ha:/partners/<id>/surface/i18n/vi-85.ail`

```yaml
# Minimum required keys
<id>.my_tool.label:   "Công cụ của tôi"
<id>.my_tool.tooltip: "Mô tả ngắn"
```

---

## Step 3 — Create Flutter widget (10 min)

```dart
// ha:/partners/<id>/surface/lib/my_partner_tool.dart
import 'package:flutter/material.dart';

class MyPartnerTool extends StatelessWidget {
  const MyPartnerTool({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(16),
      child: const Text('My Tool'),
    );
  }
}
```

Register in Flutter surface `renderComponent()`:

```dart
// ha:/e/hace/avs/lib/shared/ars/dart_binding.dart
Widget renderComponent(String component) {
  switch (component) {
    case 'MyPartnerTool': return const MyPartnerTool();
    // ... existing cases
    default: return Text('[$component]');
  }
}
```

---

## Step 4 — Test the mount (5 min)

```dart
// Quick test in Flutter main.dart or test file
final result = await AvseSurface.instance.call(
  'avs.<id>.tools.reg.side.p.my_tool',
  'partner://<id>',
);
print(result); // OK:MyPartnerTool|EV:dage-...|TRACE:avse-...
```

Check `dage.log` for evidence:

```
avse.execution|actor=partner://<id>,intent=avs.<id>...,status=OK,tick=0
```

---

## Step 5 — Pack as .aso (5 min)

```yaml
# ha:/partners/<id>/surface/manifest.ail
id:        "aso.<id>.my_tool.v1"
type:      "widget"
version:   "1.0.0"
authority: "partner://<id>"
srfn:      "avs.<id>.tools.reg.side.p.my_tool"
i18n_ref:  "ha:/partners/<id>/surface/i18n/"
hooks:     ["wid-my_tool"]
```

```bash
# Pack (requires hace CLI)
hace surface pack --aso aso.<id>.my_tool.v1
# -> aso.<id>.my_tool.v1.aso
```

---

## Common Errors

| Error | Fix |
|-------|-----|
| `AUTHORITY_DENIED` | actor must start with `partner://<id>` |
| `INVALID_SRFN` | Check SRFN registered in SrfnResolver |
| `i18n bundle missing` | Create vi-85.ail + en-US.ail |
| `DLL not found` | Copy avse.dll to windows/runner/ |

---

## Key Rules (SRFN-004, AVSE-001)

```
- Namespace: avs.<id>.* only — cannot touch avs.hace.* or avs.core.*
- reg.overlay: FORBIDDEN for partners (authority_level 100 = Royal)
- AVSE call: AvseSurface.instance.call() always — never ArsRuntime direct
- i18n: vi-85 + en-US bundles mandatory
```
