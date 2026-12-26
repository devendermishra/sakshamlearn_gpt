# Task: one mainline Android application

## Scope and behavior

Android builds produce only Saksham (`org.saksham.learn`) at `target/Saksham-Android.apk`. Remove the separate verification distribution and reject its obsolete switch. Preserve the existing update-signing certificate, learner files, package/namespace/JNI identity, offline policy, and lifecycle behavior.

## Approach and ownership

The packaging and shared verification scripts no longer select a distribution. The identity adapter always restores the mainline labels and clears managed suffixes, including generated settings from older builds. It validates template and identity drift before writing generated files. CI packages only the mainline app. Regression checks cover idempotency, stale generated settings, rejected identity drift, and obsolete-switch rejection.

The change does not install, uninstall, import, or remove any existing app/profile. Runtime Rust, JavaScript, Kotlin, and saved-data schemas are unchanged.

## Verification

Completed local validation:

- Workspace gate (node tools/verify.cjs): Rust formatting, strict workspace/all-targets Clippy, 97 Rust tests, 23 JavaScript tests, architecture/dependency checks, Node syntax, documentation links/imports, and desktop build passed.
- PowerShell syntax and Android identity regression checks passed, including idempotency, stale suffix/label reset, rejected package/namespace/resource/launcher/shared-user drift, and obsolete-switch rejection before side effects.
- Offline Wry patch checks and Kotlin startup/lifecycle checks passed.
- A fresh signed ARM64 release build passed final package, application/launcher label, release/debuggable, component/permission, and previous-certificate comparison guards. Mainline identity is org.saksham.learn, labelled Saksham.
- APK: target/Saksham-Android.apk; 11337224 bytes; SHA-256 729F017701DABDBC8134D9034060DBCB63E4FF6994F54D3CDCA800D4C6188A37.
- The obsolete generated verification APK was removed from the standard target output.

The build retains existing upstream Gradle deprecation warnings. A remote CI run and physical tablet acceptance are not claimed. The full Windows UI suite was not rerun for these packaging-only changes; the previously identified Hindi renderer pixel-equality issue is unchanged and remains outside this task. No runtime source, learner profile, or signing key was modified.
