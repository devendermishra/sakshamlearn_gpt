# Task: installable Android verification variant

## Scope

The user requested a committed, separately named Android build that can be installed without removing the existing Saksham installation. Keep the normal distribution at `org.saksham.learn`; add the explicit `-VerificationBuild` option for `org.saksham.learn.verify` with application/launcher label **Saksham Verify** and output `target/Saksham-Verify-Android.apk`.

The verification installation has its own profile and learner data. Namespace/JNI bindings and the existing signing material remain compatible. The build validates the final APK identity and labels, protects the normal APK destination, and resets generated identity when switching back to a normal build.

## Verification and handoff

Completed local validation:

- Identity regression checks passed: verification/normal package selection and both manifest labels, unchanged namespace/JNI bindings, repeatability, normal reset, unique release-signing patch anchor, rejected template drift/shared-user configuration, and protected normal output path.
- The pinned Wry offline patch tests and fresh ARM64 Dioxus release compilation passed. Focused offline packaging with `./build-android.ps1 -VerificationBuild -UseExistingBuild -Offline` passed all final APK guards. The label check accepts aapt's variable field spacing while checking the exact launcher class and name.
- Final APK package: `org.saksham.learn.verify`. Both application and launcher labels are `Saksham Verify`. Release/debuggable, background-component, shared-user, and distribution-specific permission checks passed.
- Kotlin startup/lifecycle checks passed for deferred content, attachment, API 24–35, null/OEM insets, keyboard, resume, and destruction.
- A verification build rejected the normal APK as its previous artifact. Switching the generated project back to normal packaging with a custom output used the standard normal APK for its certificate comparison. The regenerated normal APK is byte-identical to the original; the original file was unchanged (SHA-256 `729F017701DABDBC8134D9034060DBCB63E4FF6994F54D3CDCA800D4C6188A37`).
- Signature verification passed for the original, verification, and regenerated normal APKs. All have certificate SHA-256 `06ed426346a64889b2343250b39264406380d3193b4a193347d4b539be106a74`.
- The final workspace gate passed formatting, strict Clippy, 97 Rust tests, 23 JavaScript tests, architecture/dependency policy, Node syntax, documentation imports/links, and desktop build. PowerShell syntax and `git diff --check` passed separately.

Deliverable: `target/Saksham-Verify-Android.apk` (11,337,200 bytes), SHA-256 `6EDEDFB9F873CD6F4274B616C07FABEEC4573FCDD7BEA1B735E2772DEECEF78C`.

The build retains upstream Gradle/Kotlin/R8 deprecation warnings. The CI workflow now packages normal and verification distributions; a remote Actions run is not claimed. No Android device was installed, uninstalled, or modified. The user can install this separate APK and perform physical acceptance; existing-data retention during an in-place normal update is a separate check.
