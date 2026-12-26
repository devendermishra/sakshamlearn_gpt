# Android packaging and acceptance

The checked-in adapter sources are `android/MainActivity.kt`, `OfflinePolicy.kt`, `network_security_config.xml`, and `patch-generated.ps1`. `build-android.ps1` generates the Dioxus/Gradle project under `target`, applies those sources/guards, validates permissions and signing, and emits `target/Saksham-Android.apk`.

Keep Dioxus CLI 0.7.10, a complete JDK 17 or 21 (including `javac` and `jlink`), SDK/build tools 35, and NDK 27.2.12479018 aligned with the tested setup. Generated Wry template changes must fail visibly so the offline/lifecycle patches can be reviewed.

## Signing and updates

Keep application ID `org.saksham.learn`. The local build defaults to the existing Android debug keystore; `-SigningKey` selects an existing key explicitly. The script compares the previous APK's certificate where available. Preserve that key/certificate for in-place tablet updates, and keep keys outside version control.

CI generates a separate disposable validation key and checks the packaging pipeline. That APK is not an update for the installed tablets. Use the original local signing material for real update acceptance.

## Mainline distribution

Android packaging produces one application: **Saksham**, package `org.saksham.learn`, output `target/Saksham-Android.apk`. Build the signed ARM64 release with the existing update key:

```powershell
./build-android.ps1
# Full packaging, identity, offline, and lifecycle gate:
./tools/verify-android.ps1 -Mode All
```

The former separate verification application has been retired. The old verification switch is rejected by the build, verification, and identity scripts. Generated projects left by older builds have their managed suffixes cleared and both launcher/application labels restored before packaging. Unexpected package, namespace, launcher, shared-user, or resource-name changes fail validation before generated files are changed.

The existing signing certificate and package identity remain required for updates. Previously installed separate verification profiles remain separate; the mainline app does not import or delete them. No installation or data migration is performed by the build. See the [mainline transition record](tasks/mainline-android.md) for scope and validation.

## Release versions

The current mainline release is **0.1.1**, Android build **2**. Keep the root Cargo package version and `android/release.json` version name aligned, and increase the Android version code for a new release. The identity adapter sets both values in the generated Gradle project. Final APK inspection checks the embedded version against this configuration and rejects stale packaging.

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
