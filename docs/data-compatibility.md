# Saved-data and identity contracts

The architecture migration changes ownership and source locations. It must preserve the meaning of existing learner data.

## Stable representations

- Keep serde names, defaults, optional fields, enum representations, and version rejection behavior compatible. Preserve old session/history migration and conservative evidence migration.
- Content IDs, topic revisions, exercise IDs, competency provenance, and submission IDs identify saved work. Daily task IDs derive from source identity, not display position. Hindi/English math shares the same identity.
- Keep `progress.json` and `learner-work` filenames/keys, calibration values, saved answers, helper drafts, recall sessions, observation records, and ink coordinate conventions stable.
- A failed read must leave the file intact. Do not write default data over corrupt or unsupported input, including from late canvas events.

## Daily exercise save protocol

1. Calculate candidate progress/evidence from the submitted input.
2. Sort and deduplicate evidence by the existing submission identity and commit the canonical learner state synchronously.
3. Only after that succeeds, queue the separate daily-work snapshot and publish optimistic in-memory progress.
4. Canonical failure retains the candidate for retry and does not publish it. Work-file failure retains optimistic progress and displays save/retry feedback.
5. Restart may replay evidence from the daily snapshot. Deduplication prevents an additional attempt for the same submission.

The two files are not an atomic transaction. A canonical attempt may be durable even when the separate completion snapshot failed. Preserve this distinction in application operations and tests.

## Storage and publication

The app's single ordered writer coalesces pending snapshots for the same path and retains all completion callbacks. Flush boundaries wait for queued work. Atomic JSON replacement flushes/syncs a temporary file before replacement and retains the existing Windows contention retry behavior.

Only publish durable learner-state or catalog changes after storage success. Preserve unknown/unscored evidence and the distinction between assistance reports and independent success. Existing completion is not evidence of a correct answer.

Use synthetic fixtures or existing tests for compatibility checks. Treat a future schema or migration change as an explicit feature with its own design and recovery plan.
