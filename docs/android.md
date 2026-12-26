# Android packaging and acceptance

The checked-in adapter sources are `android/MainActivity.kt`, `OfflinePolicy.kt`, `network_security_config.xml`, and `patch-generated.ps1`. `build-android.ps1` generates the Dioxus/Gradle project under `target`, applies those sources/guards, validates permissions and signing, and emits `target/Saksham-Android.apk`.

Keep Dioxus CLI 0.7.10, a complete JDK 17 or 21 (including `javac` and `jlink`), SDK/build tools 35, and NDK 27.2.12479018 aligned with the tested setup. Generated Wry template changes must fail visibly so the offline/lifecycle patches can be reviewed.

## Signing and updates

Keep application ID `org.saksham.learn`. The local build defaults to the existing Android debug keystore; `-SigningKey` selects an existing key explicitly. The script compares the previous APK's certificate where available. Preserve that key/certificate for in-place tablet updates, and keep keys outside version control.

CI generates a separate disposable validation key and checks the packaging pipeline. That APK is not an update for the installed tablets. Use the original local signing material for real update acceptance.

## Side-by-side verification build

Use the explicit verification variant when testing alongside an existing installation:

```powershell
./build-android.ps1 -VerificationBuild
# Full packaging, identity, offline, and lifecycle gate:
./tools/verify-android.ps1 -Mode All -VerificationBuild
```

The output is `target/Saksham-Verify-Android.apk`, with launcher/application name **Saksham Verify** and application ID `org.saksham.learn.verify`. Android treats this as a separate installation with its own private files, settings, PIN, and learner progress. It starts with a fresh profile; it does not import the normal app's data. Install this APK to test without replacing or uninstalling Saksham.

`android/configure-identity.ps1` uses Gradle's `applicationIdSuffix` and changes both manifest labels. The base application ID, namespace, BuildConfig references, Kotlin/JNI class names, native code, and normal signing key stay compatible. A subsequent normal build resets the suffix and label. This follows [Android's build-variant guidance](https://developer.android.com/build/build-variants).

The default command still emits `target/Saksham-Android.apk` for `org.saksham.learn`. Verification builds cannot select that output path. Certificate comparisons default to the standard output artifact of the selected distribution, even when writing a custom output path, and final APK checks validate the selected package, application/launcher labels, and permission namespace. Regression checks cover repeat application, verification-to-normal reset, and rejected template/identity drift.

Side-by-side testing checks functionality with a separate profile; retaining existing data during an in-place update remains a separate acceptance check. See [the verification-build task record](tasks/side-by-side-android.md) for artifact evidence.

## Offline and lifecycle contracts

Retain loopback-only Dioxus IPC, request/navigation/CSP guards, bundled resources, and no external app connections. Preserve fullscreen attachment/fallback logic, keyboard handling, pause/resume flushing, and listener cleanup. Run patch and Kotlin startup regression checks after changes.

## Device acceptance record

Use Moto pad 70 pro and Samsung S9 tablet, as identified by the user. Before testing, record each exact model identifier, Android/WebView versions, installed app version, and update certificate. Keep a recoverable copy of learner data before an update.

For each device record pass/fail and evidence for:

- Install as an update and retain progress, settings, drafts, calibration, and handwriting.
- Launch/fullscreen, navigation, parent locking, keyboard dismissal, and transient bars.
- Stylus input and palm handling; guide alignment; interrupted stroke, background/resume, restart, and reload.
- English/Hindi/math, daily/adaptive sessions, worksheets, Basic, literacy, and ABA routes.
- Airplane-mode restart, offline content, and save-error/retry behavior.

Use ADB/device observations for physical checks. A desktop screenshot, Kotlin double, or successful APK build is not a physical-device pass.
