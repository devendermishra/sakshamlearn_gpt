# Development setup

Run commands from the repository root. Rust is pinned by `rust-toolchain.toml`; Node is pinned by `.node-version`; pnpm and Playwright are pinned by `package.json` and `pnpm-lock.yaml`. Keep Cargo and Node lockfiles checked in.

## Windows preview and checks

Install Rust with the MSVC target and Visual Studio C++ build tools, Microsoft Edge/WebView2, Node 24.24.0, and pnpm 11.25.0. Then run:

```powershell
pnpm install --frozen-lockfile
cargo test --locked --workspace
cargo build --locked
pnpm test
pnpm check
pnpm test:ui
```

The UI harness uses Edge for headless canvas tests and WebView2 CDP for the desktop app. It requires Windows for app UI checks. Use `SAKSHAM_DESKTOP_EXE` to select a separately built preview. Tests must still provide isolated learner and WebView profiles.

`cargo run --locked` opens the normal preview and can use the real local learner profile. Use the test harness for automated checks.

## Android

Install Dioxus CLI 0.7.10, a complete JDK 17 or 21 (including `javac` and `jlink`), Android SDK platform/build tools 35, platform-tools, and NDK 27.2.12479018. Set `JAVA_HOME`, `ANDROID_HOME`, and `ANDROID_NDK_HOME` to the installed locations. Add the Rust target and build:

```powershell
rustup target add aarch64-linux-android
./build-android.ps1
```

The existing signing key must be available for an installed-app update. See [Android packaging](android.md) before building or installing an APK.

Source PDFs and original worksheet documents are local authoring inputs. Core compilation uses the checked-in generated content, not those source documents. Import tools accept explicit input/output paths; use `crates/saksham-core/src/domain/content` for generated curriculum JSON.
