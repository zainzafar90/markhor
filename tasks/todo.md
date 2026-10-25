# Assigned P1 review fixes

- [x] Read repository rules and assigned review entries; identify shared owners.
- [x] Reproduce script group cleanup, cancellation, shutdown and recovery failures.
- [x] Fix script lifecycle ownership and pass each regression test.
- [x] Reproduce bounded-listing failure shared by scripts/files and composer.
- [x] Bound Git output and fallback traversal; pass enumeration regressions.
- [x] Reproduce push consent races, unknown registration and title disclosure.
- [x] Fix push operation ownership and neutral titles; pass regressions.
- [x] Reproduce revoked-device push delivery and retry authorization.
- [x] Bind push subscriptions to devices and pass revocation regressions.
- [x] Run offline Rust and web checks and count touched-file lines.
- [x] Review scoped diff and record results and remaining device gates.

## Invariants

- No live agents, external network, credential reads, commits or branch changes.
- No edits to contract or unrelated findings; preserve concurrent fixer changes.
- New regression tests must fail before their root-cause fixes.
- Files stay at most 200 lines; use domain modules with kebab-case paths.

## Verification plan

Use server harnesses, temporary SQLite stores and browser API fakes.
Run focused red/green checks per finding, then the requested workspace gates.
Set CARGO_PROFILE_DEV_DEBUG=0, CARGO_INCREMENTAL=0 and CARGO_NET_OFFLINE=true.

## Review

Focused regressions passed after observed failures on the original code.
Schema v21 binds subscriptions to devices and clears legacy unowned subscriptions.
Existing migration expectations changed only for the new schema version.
Final offline Rust formatting and Clippy passed with no warnings.
The full workspace run completed: 1,009 passed, 25 failed, 3 ignored across 127 targets.
The 25 failures cover marker, agent-crash, recovery-kill and warm-agent checks.
They encounter sandbox-denied ps execution or its missing ownership records.
Every assigned regression passed, including automatic setup cancellation and retry revocation.
Web typecheck, lint, format and build passed; all 868 tests passed.
The build emitted 15 dependency module-directive warnings.
Actual wc -l checked 72 touched files; the maximum is 198 lines.
Diff review found no unrelated feature changes or contract edits.
Version assertions in older migration tests changed solely for schema v21.
Live push delivery, phone lock screens and unrestricted process recovery remain runtime gates.
No external network, live agent prompts, repository commits or branch changes were used.
