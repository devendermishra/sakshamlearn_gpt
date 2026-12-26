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
- Initial 0.1.0/build 1 packaging reused the earlier APK; the refreshed release and current checksum are recorded below.
- The obsolete generated verification APK was removed from the standard target output.

The build retains existing upstream Gradle deprecation warnings. A remote CI run and physical tablet acceptance are not claimed. The full Windows UI suite was not rerun for these packaging-only changes; the previously identified Hindi renderer pixel-equality issue is unchanged and remains outside this task. No runtime source, learner profile, or signing key was modified.

## Release refresh

The first mainline packaging run reused the existing 0.1.0/build 1 APK because runtime inputs and release metadata were unchanged. Release 0.1.1/build 2 adds checked-in Android version metadata, aligns the root Cargo version, updates generated Gradle versions, and validates the final APK version. Refreshed release validation passed: workspace formatting/lint, all 97 Rust tests and 23 JavaScript tests, architecture/docs checks, desktop build, Android version/identity and offline-patch regressions, fresh ARM64 release packaging, signature/certificate guards, and Kotlin lifecycle checks. Direct APK inspection confirmed org.saksham.learn, version 0.1.1, version code 2. The new APK is 11336288 bytes, SHA-256 19AFFFA9AC73E4FBEA6089E22BA151BB7661359945B53DF32A1B20403C9124F7, and differs from the earlier artifact. The release folder receives both Saksham-Android.apk and Saksham-0.1.1-build2.apk, a refreshed build log, versioned build metadata, and checksum. Physical-device acceptance and remote CI remain unverified.
