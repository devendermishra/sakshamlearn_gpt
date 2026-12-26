# Project knowledge

Use these references for implementation and review. Keep this index and the affected reference current when contracts or commands change.

- [Architecture and ownership](architecture.md): layers, dependencies, and module locations.
- [Development setup](development.md): reproducible Rust, Node, desktop, and Android setup.
- [Testing and completion gates](testing.md): commands and platform coverage.
- [Saved-data compatibility](data-compatibility.md): files, identities, migration, and save/retry contracts.
- [Handwriting bridge](handwriting-bridge.md): Rust/JavaScript ownership, coordinates, and lifecycle.
- [Android packaging and acceptance](android.md): generated templates, signing, and device checks.
- [Architecture decision](adr/0001-independent-core.md): why the core is a separate crate.
- [Parsed architecture checks](adr/0002-parsed-boundary-checks.md): dependency-policy enforcement and limits.
- [Architecture hardening](tasks/architecture-hardening.md): continued rule extraction, boundary enforcement, and validation.
- [Mainline Android distribution](tasks/mainline-android.md): single app identity, retired verification option, and release validation.
- [Task template](tasks/TEMPLATE.md): scoped work, decisions, and verification evidence.
- [Modernization validation](modernization-validation.md): starting baseline and results for this migration.

Agent entry points are [AGENTS.md](../AGENTS.md), [CLAUDE.md](../CLAUDE.md), and [Cursor rules](../.cursor/rules/repository.mdc). Detailed project facts live here; entry points contain working agreements and links.
