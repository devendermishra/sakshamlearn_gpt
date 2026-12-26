# Modernization validation

This record covers the original modernization committed as `cc0c385`. Continued rule extraction and boundary enforcement have a separate [architecture-hardening validation record](tasks/architecture-hardening.md).

## Starting baseline

- Repository: `D:\Garage\sakshamlearn_gpt`.
- Starting commit: `de108014581fb7a87169bd5cc63e251406a85a3d` (Fixes). The working tree was clean.
- Baseline Rust: 84 tests passed with `cargo test --locked`.
- Baseline JavaScript: 20 tests passed across trace, pencil, day-clock, trace-guide, and English-spacing checks.

## Completed repository changes

The root app now depends on one independent core crate with domain/application modules. Storage, the ordered writer, time/identity adapters, and platform services are isolated in app infrastructure. Dioxus hooks and adaptive-session presentation are separated from the shared rules. Existing source IDs, JSON representations, save ordering, retry behavior, and offline operation remain protected by regression checks.

Root/scoped AGENTS.md files, CLAUDE.md imports, Cursor rules, the knowledge index, architecture decision, task template, pinned toolchains/dependencies, shared verification commands, and GitHub Actions jobs are present. Playwright checks use the repository dependency and shared desktop process ownership, not a personal Codex cache.

## Passing local gates

- Desktop verifier: Rust formatting, strict workspace/all-targets Clippy, 82 app tests plus 7 core tests (89 total), 22 JavaScript/architecture tests, Node syntax checks, dependency/layer checks, documentation links/imports, and the desktop build passed.
- Independent core verifier: `node tools/verify.cjs --core` passed, including the core-only build/test dependency graph and strict lint.
- All 20 `tests/*-ui.cjs` scripts passed serially across two batches. Coverage includes adaptive/daily evidence and save retries, authoring, appearance, Basic/ABA, literacy/observations, locks, tables, handwriting/tracing/eraser/layout, restart recovery, and offline policy.
- Relocated worksheet and distractor JSON parses identically to the starting commit. `git diff --check` passed. Runtime assets, JavaScript drawing sources, and checked-in Kotlin were not changed by the refactor.
- Android offline patch checks passed, including repeat application and upstream-template drift rejection.
- The ARM64 release APK built successfully at `target/Saksham-Android.apk` (11,336,512 bytes). The build's previous-APK signing-certificate comparison, release/debuggable check, and final component/permission guards passed.
- Kotlin startup lifecycle checks passed for deferred content, view attachment, API 24–35 branches, null/OEM insets behavior, keyboard, resume, and destruction.
- The workflow YAML parses and declares portable core, Windows workspace/UI, and Android jobs. A successful remote Actions run is not claimed.

New core tests cover canonical daily-save failure, unreadable-work protection, canonical-before-work ordering with optimistic publication, failed catalog publication, and planning with supplied time/identity. Existing migration/replay and handwriting regressions remain active.

## Environment and resolved prerequisite

Validation used Rust 1.94.0, Node 24.24.0, pnpm 11.25.0, Playwright 1.62.1, Dioxus 0.7.10, SDK/build tools 35, and NDK 27.2.12479018. The first Android packaging attempt found a stripped JBR 17 runtime without `jlink`; using the already installed complete Corretto JDK 21.0.1 resolved packaging and lifecycle checks. CI selects a complete Temurin JDK 17.

The successful generated Gradle/Wry build still reports upstream deprecation warnings. Review those when deliberately upgrading the pinned framework/build tooling; they did not fail the release or lifecycle checks.

## Explicitly pending

- The user chose to leave physical tablet acceptance pending. ADB detected no connected devices. Moto pad 70 pro and Samsung S9 tablet have not been installed or physically tested; exact model, Android/WebView, and installed-app versions await preflight. Use the checklist in [Android acceptance](android.md).
- GitHub Actions has not run remotely.
- Agent instruction files and local imports/links were checked against their documented loading mechanisms. Root and scoped guidance were read in this Codex session. Fresh Codex/Cursor agent-loading sessions were not launched, and Claude Code was not available on PATH.

No device learner files or signing keys were modified or added to version control. The APK is ready for the deferred device acceptance step.
