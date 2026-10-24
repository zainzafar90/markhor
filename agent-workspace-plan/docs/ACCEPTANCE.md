# Acceptance and evidence policy

The executable specification inventory is in `spec/test-cases.json`. Every case begins `not_run`. Every must-have requirement maps to at least one case. These scenarios are **specifications for future tests**, not implemented or passed tests.

## Layers

1. Pure state-machine/property tests: command idempotency, queue ordering, legal transitions, terminal event rules, stale approvals and projection rebuild equivalence.
2. Deterministic fake-harness integration: controlled acknowledgement gaps, crash points, output pressure, state queries and externally observable side-effect counters.
3. OS/process integration: actual independent services/process groups, lock contention, API/supervisor/runner death, orphan detection and resource limits.
4. Opt-in live-provider smoke: real authentication, native IDs, approvals/questions, terminal semantics, cancel/resume and selected recovery behavior on pinned versions.
5. Browser/device tests: two clients, offline return, very long history, partial Markdown, mobile approval/conflict UX, secret-safe previews.
6. Operations tests: full reboot, full disk, migrations, backup restoration, device revocation and protocol mismatch.

## Invariants to assert

At most one execution owner per native binding. A command's payload cannot change under its idempotency identity. A queued command cannot be dispatched twice merely because two clients reconnect. A queue item is not complete until terminal evidence exists. No stale owner can mutate current state. No new owner starts while the old process tree might still execute. Projections never claim events beyond the committed watermark. A replayed event cannot create another native invocation.

No client background task is needed to drain the queue. A closed tab is not a cancellation signal. Organization state does not mutate native execution. Model preferences are not rolled back by late completion callbacks. A restored database invalidates stale client cursors through generation change.

## Crash-window testing

Instrument barriers around: DB acceptance commit, dispatch claim, native send, native acknowledgement, approval issuance/decision, terminal native event, final application transaction, blob publication and projection update. Kill processes at each barrier. For uncertain native sends, assert a paused reconciliation state rather than an automatic resend.

Repeat concurrency scenarios with randomized interleavings and persist the seed on failure. A single happy-path pass is not evidence of race freedom. Add model-based tests for legal queue/run transitions and replay equivalence.

## Evidence format

For each result record: test ID, Git revision, timestamp, OS/architecture, host resources, provider versions, runtime/client versions, fixture seed, commands, expected/actual, raw-log/profiler references, result and limitations. Redact secrets and private code. Keep `not_run`, `skipped`, `blocked`, `failed` and `passed` distinct.

A simulated reboot is not a real host reboot. A fake provider session is not live Claude/Codex/OpenCode evidence. Testing on x86 is not verification of the ARM64 target. A memory budget that excludes a process must state the exclusion.

## Review thresholds

Queue/ownership/recovery/storage/security changes require independent review and relevant adversarial tests. UI-only copy/layout changes still preserve state/accessibility tests. Adapter upgrades rerun the capability probes and core live smoke cases before becoming the daily-driver default.

## Release checklist

M0–M6 gates have evidence or a user-approved scoped deferral. No known duplicate-execution or unsafe approval bug remains open. Backup restoration has been demonstrated. Long-history measurements are attached. Authentication/billing choices are explicit. Known limitations and recovery instructions are in release notes. Zain authorizes deployment to his real working environment.

## Planning-package validation

`python3 tools/check_plan.py` validates file presence, IDs, cross-references, dependency cycles and requirement/test linkage. Its success is deliberately separate from all runtime acceptance evidence above.
