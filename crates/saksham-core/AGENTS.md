# Core rules

Read the [root guidance](../../AGENTS.md) and [architecture](../../docs/architecture.md).

- This crate must build and test without Dioxus, JNI, an Android SDK, a WebView, or a filesystem adapter.
- Domain transitions receive time values and stable identities. Application ports define host capabilities; implementations stay in the app.
- Keep serialized names/defaults and bundled source identities stable. Public persisted models are shared across UI routes; moving a type must not change its JSON.
- Run `cargo test --locked -p saksham-core`, relevant workspace regressions, and `node tools/check-architecture.cjs`. Cross-layer behavior may also require Windows UI checks.
- Keep new dependencies within the reviewed allowlist in the Cargo metadata policy in `tools/check-architecture.cjs`; keep parsed source checks in `tests/architecture.rs` current. Syn/proc-macro2 are test-only dependencies. Update the architecture decision and checker deliberately if requirements change.
