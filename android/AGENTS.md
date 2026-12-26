# Android adapter rules

Read [root guidance](../AGENTS.md), [Android setup](../docs/android.md), and [the drawing bridge](../docs/handwriting-bridge.md).

- Edit checked-in Kotlin and patch scripts here. Generated Gradle/Wry output in `target` is recreated by the build.
- Preserve `org.saksham.learn` for the normal distribution, the existing update-signing certificate, offline request/CSP guards, and lifecycle flushing. Keep a single mainline application labelled `Saksham`. Keep namespace/JNI classes unchanged.
- Run `tests/android-identity.ps1` after packaging identity changes. Verify the final APK package and both application/launcher labels, and check that stale generated identity settings are reset to the mainline app.
- Keep upstream-template checks fail-closed. Run `tests/patch-android.ps1` after patch changes and `tests/android-startup.ps1` after activity/lifecycle changes.
- Test packaging with the pinned SDK/NDK/JDK setup. CI validation keys are disposable and cannot update the installed tablets.
- Verify actual fullscreen, stylus/palm handling, background/resume, offline restart, and retained work on both acceptance tablets. Mark unavailable physical checks pending.
