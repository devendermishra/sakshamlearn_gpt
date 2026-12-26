# Architecture and ownership

Saksham remains one offline application. The root Cargo package builds the Dioxus desktop/mobile app and depends on one independent `saksham-core` crate.

```text
App presentation --> Core application --> Core domain
App infrastructure --> Core ports and domain models
App composition root wires presentation, operations, and adapters
```

## Core domain

`crates/saksham-core/src/domain` owns content and language types, activity drafts, appearance settings, learner state, progress, assessment, mastery, planning, daily exercise manifests/transitions, worksheet and Basic data, literacy models, observation records, ABA practice rules, tracing models, handwriting geometry/calibration and legacy ink conversion, arithmetic helper rules, authoring defaults, and rough-work conversion. Curriculum Rust/JSON sources live under `domain/content`. Shared assets remain in the repository's `assets` directory.

Domain rules receive their learning day, sample date, and attempt timestamp from callers. They do not read the wall clock, perform file I/O, or import the app, Dioxus, or JNI. Local ID defaults and the existing PIN implementation retain their previous algorithms and serialized representations.

## Core application

`application/daily.rs` coordinates canonical evidence and queued daily-work snapshots. `application/state.rs` coordinates durable state/catalog publication and evidence deduplication. `application/planning.rs` builds recommendations through clock and identity ports. `application/ports.rs` defines host capabilities.

The core has no dependency on the root app. Cargo enforces that direction, while the core integration test `tests/architecture.rs` parses Rust source boundaries and `tools/check-architecture.cjs` validates Cargo dependency metadata. Parsed checks cover aliases, grouped/relative paths, macro arguments, and source-module escapes without flagging harmless comments/strings. They supplement the compiler and do not perform type inference or arbitrary macro expansion. See [decision 0002](adr/0002-parsed-boundary-checks.md).

## App adapters and composition

`src/infrastructure/storage.rs` decodes files, invokes pure migration, writes atomic JSON snapshots, and adapts the state-store port. `writer.rs` owns the ordered/coalescing writer and flush acknowledgements. `clock.rs` supplies time and IDs. `platform.rs` supplies desktop/Android paths and device services.

`src/presentation/persistence.rs` owns Dioxus load/save hooks; `adaptive.rs` renders adaptive sessions; `illustration.rs` resolves picture presentation. Existing feature UI modules stay under `src`, with their shared data/rules imported from the core. `src/main.rs` remains the composition root for navigation, app dependencies, and callbacks.

JavaScript canvas rendering and checked-in Android Kotlin remain host adapters. Preserve their contracts when moving Rust code. Read [data compatibility](data-compatibility.md) and [the drawing bridge](handwriting-bridge.md) before changing persistence or lifecycle paths.
