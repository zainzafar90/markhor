# Assigned P1 review fixes

Scope: agent-hardening items 1–6; composer items 4–5.
No live agents, external network, credentials, commits, or branch changes.
Keep every touched file at or below 200 lines.

- [x] Read repository rules, contracts, reviews, and affected flows.
- [x] Hardening 1: reproduce lost-session ownership with fake Claude;
  acknowledge durable replacement ownership before sending its prompt;
  use the current identity when parking. Keep contract edits unnecessary.
- [x] Hardening 2: reproduce null mutation through approval; preserve opaque
  JSON and default only typed protocol fields in Claude's parser.
- [x] Hardening 3: reproduce retry exhaustion before prompt acknowledgment;
  resolve delivery, await native cancellation, retain uncertainty on failure.
- [x] Hardening 4: reproduce explicit client-ID mismatches and untimed history;
  allow only unambiguous legacy fallback.
- [x] Hardening 5: reproduce pre-dispatch compaction in both adapters;
  require evidence at or after dispatch and reject unrelated ownership.
- [x] Hardening 6: reproduce image_error in a success envelope; classify failed.
- [x] Composer 4: reproduce startup-hook effects with fake discovery;
  disable hooks for discovery without changing native configuration.
- [x] Composer 5: reproduce concurrent, evicted, and failed probes;
  cap active work, retain in-flight ownership, and cache failures briefly.
- [x] Observe a failing regression per finding, then passing fixes; review diffs.
- [x] Run offline Rust fmt, workspace clippy, and workspace tests; record failures.
- [x] Web: typecheck, lint, format check, tests, build.
- [x] Count touched-file lines and record check counts and remaining gates.

## Review

The sandbox rejects macOS `ps` marker lookups with EPERM. Production recovery
fails closed before sending the replacement prompt. The server fake uses a
deterministic start marker to test actual SQLite commit ordering, recovery reads,
and warm identity transfer. Real OS boot cleanup remains an environment gate.

All eight assigned findings were confirmed and fixed. No findings were skipped.
Contract files, web source, branches, and commits were unchanged.

Proof by finding:
- Hardening 1: `session-ownership.rs` tests gate prompts on acknowledgment,
  reject missing ownership, and honor cancellation; server replacement tests
  verify committed ownership before the prompt, recovery reads, and warm parking.
- Hardening 2: `approval-null.rs` preserves nested null arguments and question
  payloads while known nullable protocol fields receive typed defaults.
- Hardening 3: `retry-stop.rs` tests delayed and unresolved prompt replies,
  confirmed cancellation, and Unknown when native cancellation is unconfirmed.
- Hardening 4: Codex reconciliation tests reject other client IDs and untimed
  legacy completions while preserving an exact client-ID match.
- Hardening 5: both adapters reject pre-dispatch compaction; Claude rejects
  automatic boundaries, and Codex rejects ambiguous second-precision evidence.
- Hardening 6: the image-error success-envelope regression ends Failed.
- Composer 4: command discovery suppresses hooks; user-requested turns retain them.
- Composer 5: admission tests cap probes at four, prevent in-flight eviction,
  cache failures, and retain ownership through cancellation, timeout, and cleanup.

Final checks, with the requested Cargo environment:
- `cargo fmt --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed, zero warnings.
- `RUST_TEST_THREADS=4 cargo test --workspace --no-fail-fast`: 1,007 passed,
  26 failed, 3 ignored across 124 targets. All assigned regression tests passed.
- Of the 26 failures, 25 depend on the sandbox-denied process marker lookup.
  The remaining Codex warm-output assertion passed 5/5 focused reruns; its
  runtime files were outside this assignment and remain unchanged.
- Web typecheck, lint, format check, tests, and build: all passed.
  Web tests: 858 passed, zero failed. Format check: 693 files.
  Build: 15 dependency module-directive warnings.
- `git diff --check`: passed. Touched files: all at most 199 lines.

Remaining gates: native CLI smoke checks and real macOS process-marker/boot
cleanup verification outside this sandbox. No device UI check is required.
Logs: `/tmp/zenro-p1-workspace-final.log`, `/tmp/zenro-p1-clippy-final.log`,
`/tmp/zenro-p1-fmt-final.log`, `/tmp/zenro-p1-web-*.log`.
