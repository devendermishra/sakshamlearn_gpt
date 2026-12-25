# Verification rules

Follow [root guidance](../AGENTS.md) and [the test matrix](../docs/testing.md).

- Use repository-pinned Playwright through `require('playwright')`. Do not resolve dependencies through a personal Codex installation.
- Desktop UI checks own isolated learner and WebView profiles under `target`. Use `support/desktop.cjs` to spawn the preview and preserve cleanup on failures.
- Keep migration, write-failure, replay, handwriting, and offline checks meaningful. Fix the cause of a failure; do not weaken assertions to complete a refactor.
- UI checks run serially through `node tools/test-ui.cjs`. Screenshots are diagnostics, not proof that device stylus or lifecycle behavior passed.
- Keep each test runnable directly and preserve a nonzero exit status on failure.
