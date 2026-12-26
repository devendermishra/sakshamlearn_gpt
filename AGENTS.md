# Working in SakshamLearn

Saksham is an offline Rust/Dioxus learning app for Android tablets, with a Windows desktop preview. Start with [the knowledge index](docs/README.md), [architecture](docs/architecture.md), and [verification](docs/testing.md).

## Changes and boundaries

- Keep domain models and learning rules in `crates/saksham-core/src/domain`. Application operations belong in the core's `application` directory. Dioxus, filesystem writers, wall clocks, JNI, and device integration belong in the app.
- The app composes core operations with adapters. Domain code must not depend on application operations; infrastructure must not depend on presentation.
- Preserve saved JSON fields/defaults, content revisions and IDs, submission IDs, handwriting coordinates, India learning dates, the normal Android application identity, and update-signing compatibility. Use the documented verification variant for side-by-side testing. Read [data compatibility](docs/data-compatibility.md) before changing these paths.
- Keep the daily two-file save protocol: canonical evidence becomes durable first, then queue the separate work snapshot and publish optimistic progress. Preserve the distinct failure/retry paths.
- Use small interfaces for capabilities that need substitution. Prefer ordinary Rust functions, structs, enums, and modules for learning rules.

## Workflow

1. Read the nearest scoped `AGENTS.md`, inspect the relevant code/tests, and check `git status` before editing.
2. Keep changes focused. Reuse existing behavior tests and add coverage for changed contracts or failure paths.
3. Run the relevant checks from [testing](docs/testing.md). Before a full handoff, run the workspace, architecture, lint, and applicable UI/platform gates. Distinguish a blocked check from a pass.
4. Update the affected canonical documentation in the same change. Record consequential architecture choices in `docs/adr/`.
5. Report what changed, what ran, failures or limitations, and any device checks still pending. Use [the task template](docs/tasks/TEMPLATE.md) when a task spans several steps.

Do not commit learner profiles, signing keys, generated `target` output, or temporary review images. Source PDFs in `books` and `practice_books` remain local inputs; runtime content is bundled.

## Review focus

Review dependency direction, state transitions and retry behavior, serialized compatibility, and meaningful verification. Never infer clinical ability or scored handwriting from unscored evidence. Consult [Android](docs/android.md) and [the drawing bridge](docs/handwriting-bridge.md) for platform changes.
