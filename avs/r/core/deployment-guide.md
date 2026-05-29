# AVS DEPLOYMENT GUIDE — Build, Package, Run

```yaml
header:
  id: AVS://deployment.guide.v1
  intent: DECLARE_SCHEMA
  status: ACTIVE
  locale: vi-85
  author: CSA
  date: 2026-03-21
  parent: AVS://runtime.system.ars.v1
```

## I. Prerequisites

```bash
# Required tools
rustup default stable   # Rust 1.75+
flutter --version       # Flutter 3.16+ (Desktop enabled)
cargo install cargo-watch   # hot-reload during dev

# Enable Flutter desktop
flutter config --enable-windows-desktop
flutter config --enable-linux-desktop
flutter config --enable-web
```

## II. Repository Layout

```
/hace_studio_reda_v1/
├── avs/                    <- Flutter surface (pubspec.yaml)
│   ├── lib/
│   │   ├── main.dart
│   │   └── shared/ars/
│   │       ├── dart_binding.dart
│   │       ├── abi_types.dart
│   │       └── rac_client.dart
│   └── pubspec.yaml
│
├── reactor/                <- Rust ARS (Cargo.toml workspace)
│   ├── Cargo.toml          <- workspace
│   ├── core/
│   ├── bridge/
│   ├── adapter/
│   └── execution/
│
└── scripts/
    ├── build.sh            <- Full build
    ├── pack-aso.sh         <- Package .aso
    └── dev-watch.sh        <- Hot-reload dev
```

## III. Step 1 — Build Rust (ARS)

```bash
# From reactor/ directory
cd reactor/
cargo build --release

# Output:
#   Windows: target/release/avs_runtime.dll
#   Linux:   target/release/libavs_runtime.so
#   macOS:   target/release/libavs_runtime.dylib

# Run tests first!
cargo test --package avs_runtime
```

## IV. Step 2 — Copy .dll to Flutter

```bash
# Windows
cp reactor/target/release/avs_runtime.dll avs/windows/runner/

# Linux
cp reactor/target/release/libavs_runtime.so avs/linux/
```

## V. Step 3 — Flutter Build

```bash
cd avs/

# Windows desktop
flutter build windows --release

# Web
flutter build web --release

# Run (dev)
flutter run -d windows
```

## VI. Step 4 — pubspec.yaml (Flutter)

```yaml
# avs/pubspec.yaml
name: hace_studio_surface
version: 1.0.0+1

environment:
  sdk: ">=3.0.0 <4.0.0"

dependencies:
  flutter:
    sdk: flutter
  ffi:          ^2.1.0
  riverpod:     ^2.4.0
  flutter_riverpod: ^2.4.0
  # bincode Dart equivalent (JSON fallback):
  msgpack_dart: ^2.0.0

flutter:
  uses-material-design: true
```

## VII. Step 5 — Cargo.toml (Workspace)

```toml
# reactor/Cargo.toml
[workspace]
members = ["core", "bridge", "adapter", "execution", "validation"]
resolver = "2"

[workspace.dependencies]
bincode  = "1"
serde    = { version = "1", features = ["derive"] }
tokio    = { version = "1", features = ["full"] }
tracing  = "0.1"
libc     = "0.2"
sha2     = "0.10"
rusqlite = { version = "0.31", features = ["bundled"] }

# reactor/bridge/Cargo.toml
[package]
name = "avs_runtime"
version = "1.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
workspace = true
```

## VIII. Step 6 — Dev Mode (Hot-reload)

```bash
# Terminal 1: Rust watch (rebuild .dll on change)
cd reactor/
cargo watch -x "build --release" -w src/

# Terminal 2: Flutter run (hot-reload on .dll change)
cd avs/
flutter run -d windows
```

## IX. Step 7 — Package .aso

```bash
# Pack surface artifact for Marda
cd avs/
./scripts/pack-aso.sh --name my_surface --version 1.0.0

# Output: my_surface-1.0.0.aso
# Structure:
#   manifest.ail
#   payload/avs_runtime.dll
#   payload/my_surface.dll (Flutter compiled)
#   seal.sig               (Alue seal — requires hace seal command)
```

## X. Verification Checklist

```yaml
before_build:
  - [ ] cargo test --package avs_runtime (all TV-* pass)
  - [ ] flutter analyze (0 errors)
  - [ ] ABI version match: avs_version() == "avs-ars-v1"

before_deploy:
  - [ ] avs_runtime.dll in windows/runner/
  - [ ] flutter build windows --release succeeds
  - [ ] Authority test: partner cannot mount reg.overlay

before_package_aso:
  - [ ] manifest.ail has valid id + version
  - [ ] hace seal my_surface.aso (Alue seal required)
  - [ ] Thumbnail in public/thumbnails/
```

## XI. Environment Variables

```bash
# ARS runtime config
ARS_MODE=live          # live | mock
ARS_LOG_LEVEL=info     # debug | info | warn | error
ARS_ADAPTER_TIMEOUT=5000  # ms
ARS_DAGE_EMIT=true     # enable DAGE evidence emission

# Overrides for dev
ARS_MODE=mock flutter run -d windows
```

## XII. Troubleshooting

```yaml
issues:

  dll_not_found:
    error: "Failed to open avs_runtime.dll"
    fix:   "Ensure reactor/target/release/avs_runtime.dll is in avs/windows/runner/"

  abi_mismatch:
    error: "ABI mismatch: expected avs-ars-v1"
    fix:   "Rebuild Rust AND Dart together — version must match"

  authority_denied:
    error: "ArsError::AuthorityDenied"
    fix:   "Check actor QID prefix: core:// system:// partner://"

  adapter_timeout:
    error: "ArsError::AdapterTimeout"
    fix:   "Set ARS_MODE=mock for offline dev; check ha:/ filesystem access"
```
