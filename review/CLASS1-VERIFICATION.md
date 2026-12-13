# Class 1 verification — 13 December 2026

Repository: `D:\Garage\sakshamlearn_gpt`
Branch: `main_class_1`

## Curriculum checks

| Subject | Baseline lesson exercises | Updated lesson exercises |
|---|---:|---:|
| English | 191 | 591 |
| Hindi | 524 | 1,818 |
| Mathematics | 83 | 222 |

Counts exclude recall questions, worksheets and duplicate mathematics translations. Tests require at least twice each subject's baseline count and compare every original Class 1 topic, exercise, answer and ordering against the immutable baseline snapshot.

The chapter inventory covers all 9 English, 19 Hindi and 13 mathematics source chapter PDFs, with source page ranges and exercise topic IDs. Three introductory PDFs informed the content approach. Original practice adds language comprehension, contextual vocabulary, recognition, writing and adult-led dictation; mathematics adds spatial concepts, shapes, measurement, patterns, time, grouping, money and data interpretation. English and Hindi each include 60 distinct reading-only cards, using explicit, unscored completion.

See `CLASS1-COVERAGE.md`, `class1-coverage.json`, and `class1-baseline.json` in this directory. The authored generator is `tools/generate_class1_content.py`.

## Daily-plan checks

Both Class 1 plans contain the same complete task-ID set: lesson exercises, recall, worksheets and all 68 Basic activities. Tests verify 30/60 days, Class 1 only, one reading card per language each 60-day-plan day, two per language each 30-day-plan day, deterministic scheduling, dependent writing chains, shared completion and separate navigation.

Versions 1 and 2 migrate to version 3 with byte-for-byte backups before atomic replacement. Tests cover old plan selections, relocated bookmarks, retained completion and ink, archived Class 2 records, correction recovery, corrupt/unsupported saves, and conflicting migration backups. Legacy Class 2 catalog data and saved adaptive sessions remain readable internally.

## Rust and JavaScript checks

- `cargo test --locked`: **83 passed**, including an independent check of the new displayed arithmetic answers. Passed in the final D: repository after transfer.
- `cargo build --locked`: Windows desktop build passed in both the staging workspace and the final D: repository.
- `node --test tests/english-spacing.cjs tests/trace.cjs tests/pencil.cjs tests/day-clock.cjs`: **14 passed**.
- Current branding source files match the visually reviewed staging sources; the original curriculum transfer was also hash-verified.
- Final repository git diff --check: passed.

## Desktop UI checks

Passed using isolated learner profiles:

- `daily-exercises-ui.cjs`: both plans, large readable text, English/Hindi reading, lock/unlock, shared completion, drawing, restart recovery, wrong-answer correction, old-save migration, corrupt-save preservation, standalone reading and repeat rewards.
- `adaptive-learning-ui.cjs`: assistance/error recovery, canonical save failure and retry, deduplication, parent PIN, budgets and session restart.
- `choice-controls-ui.cjs`: four choices, accessible feedback, stable saved indices, pictures, binary formats, parent authoring and tablet-width layouts.
- `english-spacing-ui.cjs`: calibrated guides, multiline writing, legacy ink alignment and restart.
- `english-alphabet-row-ui.cjs`: all 52 letters at two widths, practice/lesson paths and saved ink.
- `exercise-lock-ui.cjs`: lessons, recall, Basic, ABA, rough sheets, tracing, worksheets, daily plans, breaks and restart.
- `handwriting-lifecycle-ui.cjs`: active-stroke saving, pause/navigation, remounts and duplicate prevention.
- `offline-ui.cjs`: shipped CSP allows local UI traffic and blocks external fetches, images, sockets, styles, forms and frames.

Screenshots remain in the staging workspace's `target/*-review` folders. Reading was visually checked at 800, 1024 and 1280 pixel widths; source Hindi pages were rendered to check extraction errors and chapter wording.

## Android APK

- Fresh optimized ARM64 release build: **passed** using the existing Corretto 21 JDK and Android NDK 27.2.12479018.
- Output: `target/Saksham-Android.apk`.
- Size: **12,158,556 bytes**.
- SHA-256: `c181b09ed17f5e1b5057385076febadf0b898e81e033377b48c4711aa555679a`.
- Signature verification and comparison to the previous APK: **passed**, using the existing signing key.
- Build-script checks: non-debuggable release, required localhost Internet permission, no unexpected permissions, background services, providers or receivers: **passed**.
- Packaged native library: `lib/arm64-v8a/libmain.so`.
- Binary content checks found English/Hindi reading card 60, mathematics chapter 13 and the Class 1 60-day plan label in the packaged native library.

The first build attempt stopped before compilation because `JAVA_HOME` was unset. Setting it to the already installed JDK resolved the prerequisite; signing checks were retained.

## Tablet acceptance still required

No physical tablet installation or device testing was performed. Check update installation with existing progress, active stylus input, palm rejection, physical guide calibration, airplane-mode restart, landscape layout, Focus Mode and storage-failure handling on the tablet. Desktop and packaging checks do not establish these device results.

## Class 1 branding update

The header now includes the existing Saksham logo, a prominent numeral 1 and a localized Class 1 / कक्षा 1 badge. The Android app and launcher activity are named **Saksham Class 1**. Both regular and round launcher icons use the original logo with a vector numeral-1 badge positioned inside the round mask. The package ID and signing key are retained.

`node tests/branding-ui.cjs` passed: embedded offline logo loading, bilingual branding, header navigation and 800/1024/1280 layouts. The square and round launcher vector previews were visually inspected. The final APK resource table and manifest verify the Class 1 icon for both `icon` and `roundIcon`, and the Class 1 label for the app and launcher activity.
