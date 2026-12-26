# Task: finish rule extraction and strengthen architecture checks

## Scope and behavior

After committing the original modernization as `cc0c385`, the user selected continued architecture cleanup and stronger boundary enforcement. Preserve learning behavior, serialized data, paper geometry, ink conversion, offline operation, and Android update identity. Physical tablet acceptance remains deferred.

## Approach and ownership

- Move paper calibration/geometry and legacy alphabet-ink conversion from Dioxus writing code into the core.
- Move arithmetic tally/place-value rules and parent-authoring defaults/paper changes into the core. Move their existing behavior tests with them.
- Import shared paper models directly from the core in UI code.
- Add parsed Rust boundary checks and Cargo metadata dependency policy with regression cases for bypasses and false positives. Record the rationale in [decision 0002](../adr/0002-parsed-boundary-checks.md).
- Give the exhaustive glyph-rendering check a bounded 15-minute budget and model/elapsed progress logs; other UI scripts retain their four-minute budgets.

## Verification

Passing local checks:

- Workspace gate: `node tools/verify.cjs --format` passed formatting, strict all-targets Clippy, 75 app tests, 14 core tests, 8 parsed architecture tests (97 Rust tests total), all 23 JavaScript tests, Node syntax, Cargo dependency policy, agent imports/documentation links, and the desktop build.
- Independent core gate: `node tools/verify.cjs --core --format` passed after the final conditional-module regression cases. No app, WebView, JNI, or Android build is needed for this gate.
- The standalone `node tools/check-architecture.cjs` entry point passed. Boundary regressions cover grouped/renamed/re-exported imports, relative aliases, macro paths, hidden includes, clock imports, broad root globs, direct/nested conditional module-path escapes, invalid syntax, and harmless comments/strings.
- All 20 `tests/*-ui.cjs` scripts passed across serial batches through `node tools/test-ui.cjs`, including handwriting/calibration, authoring, arithmetic, restart/save-retry, layout, adaptive/daily, and offline checks. The initial run and a retry after Android compilation both reached the renderer's old four-minute limit. With a dedicated 15-minute cap, all 546 alphabet/matra models completed in 265 seconds, followed by the existing layout/undo assertions. Coverage and assertions are unchanged; progress timing now makes slow runs observable.
- `tools/verify-android.ps1 -Mode All` passed offline template patching, ARM64 release packaging, previous-APK certificate comparison, release/manifest/permission guards, and Kotlin startup/lifecycle checks. It used the existing signing key and installed Corretto 21.0.1/SDK 35/NDK 27.2.12479018 setup.
- The resulting `target/Saksham-Android.apk` is 11,337,224 bytes; SHA-256: `729F017701DABDBC8134D9034060DBCB63E4FF6994F54D3CDCA800D4C6188A37`.
- `git diff --check` passed. Bundled content/JSON, runtime drawing JavaScript, assets, checked-in Kotlin, and persisted schema declarations were unchanged in this phase.

## Completion and handoff

Rule extraction, enforcement, and the associated knowledge-base updates are complete. Existing behavior tests moved with the rules; the production core dependency allowlist is unchanged. Syn/proc-macro2 are test-only dependencies.

Remote CI and fresh provider sessions remain unverified. Physical acceptance on Moto pad 70 pro and Samsung S9 tablet remains deferred by the user; no device installation or physical stylus/lifecycle result is claimed.
