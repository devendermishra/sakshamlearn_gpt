# 0001 — Keep one offline app with an independent Rust core

## Decision

Retain the root Dioxus app package and extract one `saksham-core` Cargo package. Separate domain and application modules inside the core; keep presentation, ordered filesystem persistence, wall clocks, JNI, and Android integration in the app.

## Reason

The original app mixed serialized models and learning rules with UI components and storage. A separate crate gives the compiler a clear core-to-app prohibition and allows core tests without the framework/device toolchain. Source/dependency checks enforce additional module rules.

## Consequences

Move shared drafts, appearance/catalog data, and persisted feature models before relocating their rules. Keep serialized identities and save failure contracts stable. Use small ports for host capabilities and avoid a separate crate for every feature. The migration carries up-front model/test-harness work, while ongoing changes gain clear ownership and reproducible verification.

Keep the existing two-file daily save protocol. Changing it to a transaction would be a separate behavior decision.
