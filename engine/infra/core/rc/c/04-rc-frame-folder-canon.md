# RC Frame Folder Canon

## Intent
This canon fixes the minimal folder structure for a complete executable RC authority unit.

## Canonical Files
- `rc.yaml`: hard law
- `rc.md`: legal intent
- `schema.json`: jurisdiction boundary and I/O validation
- `meta.toml`: identity and compatibility
- `seal.sig`: constitutional seal

## Rule
The folder is the legal unit. Single files may be reusable components, but they are not complete RC entities by themselves.

## Execution Rule
Kernel or legal runtime loads the full folder, verifies the seal, validates compatibility, validates schema, executes constraints, and commits evidence.
