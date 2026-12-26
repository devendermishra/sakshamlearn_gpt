# Testing and completion gates

Run focused checks while changing code, then the relevant full gates before handoff. Do not count a skipped, unavailable, or failing check as a pass.

The shared local/CI gate is `node tools/verify.cjs` (Windows desktop), `node tools/verify.cjs --ui` (with all UI checks), or `node tools/verify.cjs --core` (portable core/Node checks). Pass `--format` only when intentionally applying Rust formatting.

## Portable and workspace checks

```powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked -p saksham-core
pnpm test
pnpm check
```

`pnpm test` runs deterministic JavaScript behavior tests and Cargo dependency-policy tests. Core/workspace Rust tests include parsed architecture checks. Run `cargo test --locked -p saksham-core --test architecture` to focus on Rust boundaries. `pnpm check` checks Node script syntax, repository boundaries, agent imports, and documentation links. `node tools/check-architecture.cjs` runs metadata policy plus parsed Rust boundary checks; the shared verifier uses `--metadata-only` after its Rust gate to avoid rerunning the same architecture tests. The core test target runs without a WebView or Android SDK; the root package's default feature builds the desktop app.

## Windows UI

```powershell
cargo build --locked
pnpm test:ui
# Focused examples:
node tools/test-ui.cjs daily-exercises-ui.cjs adaptive-learning-ui.cjs
node tools/test-ui.cjs handwriting-lifecycle-ui.cjs offline-ui.cjs
```

The runner executes every `tests/*-ui.cjs` check serially by default, with a per-script timeout (15 minutes for exhaustive alphabet/matra rendering, four minutes for other scripts). The renderer reports model progress and elapsed time. Scripts retain isolated profiles and save diagnostics under `target`. The three older root-level UI scripts remain directly runnable for targeted reviews.

Select checks by contract: progress/evidence changes require Rust migration/replay/failure tests plus daily/adaptive UI; drawing changes require canvas unit tests plus handwriting/tracing/layout checks; controls and parent features require their corresponding UI checks. Run the full UI suite at an architecture migration gate.

## Android and physical acceptance

```powershell
./tests/patch-android.ps1
./tests/android-identity.ps1
./build-android.ps1
./tests/android-startup.ps1
```

`tools/verify-android.ps1 -Mode All` runs the shared Android gate. It accepts explicit JDK/SDK/NDK locations and an existing signing key.

The lifecycle test runs actual checked-in Kotlin against deterministic Android/Wry doubles. Its compiler dependencies are provided by the Android build's Gradle resolution. These checks do not replace physical acceptance on Moto pad 70 pro and Samsung S9 tablet. Record exact models, OS/WebView versions, installed app versions, signing identity, and results using [Android acceptance](android.md).

## CI and definition of done

GitHub Actions runs a portable core/Node job, Windows workspace/UI checks, and Android packaging/lifecycle checks. Local scripts and CI share the commands above. CI uses a disposable validation signing key; tablet updates use the existing installed-app key.

A completed change has an explained diff, compatible data contracts, passing applicable checks, current documentation, and explicit remaining limitations. Workflow definitions alone do not establish a successful remote CI run. Physical checks remain pending until performed on both tablets.
