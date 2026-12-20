# Saksham learning files

The app uses one active `.saksham` learning file. The bundled default includes the existing Classes 1 and 2 curriculum. Imported files supply subjects, materials, paper settings and prepared daily plans. One student uses each installation.

Open **For parents → Saksham learning files** to import a file, activate an imported revision, return to the bundled default, or share the active learning file. The parent PIN, observations, appearance choices and device calibration do not come from a learning file.

## Assisted generation

Run these commands from the repository. Generator commands finish without launching the learning window.

```powershell
cargo run --locked -- --export-class2 examples/class-2.saksham
cargo run --locked -- --export-class2 examples/class-2-without-aba.saksham --without-aba
cargo run --locked -- --export-class2 examples/class-2-ruled.saksham --ruled
cargo run --locked -- --export-source class-2-source
cargo run --locked -- --build-saksham class-2-source examples/custom-class-2.saksham
cargo run --locked -- --check-saksham examples/custom-class-2.saksham
```

The source directory contains `manifest.json`, `curriculum.json`, `materials.json`, `plans.json`, and referenced images under `assets/`. Edit these structured files with developer or ChatGPT assistance. Review prompts, answer keys, language, paper settings and daily coverage before sharing. Export/build commands also create a JSON coverage report and a Markdown content review alongside the output.

Declare classes and supported capabilities in the manifest. Current capabilities are `classroom-v1`, `ruled-paper-v1`, and `aba-v1`. Additional class numbers do not introduce new exercise interactions such as algebra. Existing exercise kinds must pass the same validation in the generator and loader.

## Paper

`curriculum.paper_defaults` accepts a subject key such as `en`, a class/subject key such as `2/math`, or `*` for the file default. For example:

```json
{"2/en":{"style":"Ruled","line_mm":8.0,"margin_mm":12.0}}
```

Explicit structured tracing/table grids retain their interaction layout. Free writing and rough work can use standard ruled paper. Saved paper geometry preserves existing ink when defaults change. Parent writing history records the paper specification with new samples.

## Updates and student records

Keep a stable file ID and increase its revision for updates. Keep unchanged activity identities and revisions. Increase activity/worksheet/Basic/reading revisions when their content changes. Changed daily task sources need new occurrence IDs. Changed ABA card sequences need a new practice revision; changed tracing models need new model IDs.

Previous file revisions and work remain available. Import validates the complete archive before activation. Conflicting content claiming an existing file ID/revision is rejected. Reordering Basic activities uses stable IDs instead of attaching handwriting by list position.

Behaviour observations include hand flapping, other stimming and custom labels such as visual stimming. They remain learner-owned and accessible through the parent area when ABA teaching is omitted. Existing visual preferences, Plain background, breaks, help, Focus Mode and exercise locking remain app controls.

Imports are limited to 24 MiB compressed, 96 MiB expanded and 2,048 entries; each entry is limited to 16 MiB. Images use JPEG, PNG or WebP, with bounded dimensions. Files contain declarative learning data, not executable scripts or learner records.

Android uses the [system document picker](https://developer.android.com/training/data-storage/shared/documents-files) to copy selected content into internal staging. Sharing grants read access only to an exported learning archive through a private content provider. External file/content URLs are not loaded in the WebView.

## Verification

Run `cargo test --locked` for contract, archive, migration and existing learning regressions. Desktop UI, native Android packaging, real-tablet file selection/sharing, physical paper calibration, Focus Mode and stylus checks are also required before release. A separate student-work backup format and guided authoring editor are deferred.
