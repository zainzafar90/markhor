# INTAKE-06 follow-up: persisted body binding (builder)

**Status: fix implemented, pending Sol re-review. NOT accepted.** This
answers the one P2 in [review-60e9875.md](review-60e9875.md), which is
archived unchanged.

- **Writer:** native Claude Code session
  `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`, the sole implementation writer.
- **Base:** `phase/m1` HEAD `60e987577bca301fa6d16fff8599f892820e2135`.
- **Policy:** SHA-256 `f875954d…1959`, unchanged.
- **Not done:** Git was not invoked; there was no commit, auth or config
  change, browser or server start.

## Finding (Sol)

`bodyMatches` checked four parsed body fields but accepted extra ones. A
saved body could carry an added `settings: {model}` or
`settings: {permission_policy_ref}` and stay listable. A stale, undamaged
caller copy then merged the stored body and retry POSTed the altered intent.
The server honours, fingerprints and queues settings, so the mismatch was
detected only after acceptance.

## Fix

In `apps/web/src/intake/pending-store.ts`, `bodyMatches` now requires
`record.body` to equal **byte for byte**
`JSON.stringify({command_id, kind: "queue_next", text, expected_environment_id})`.
That object is built from the record's own `commandId`, `text` and
`environmentId`, exactly as `freezeIntent` emits it.

Effects:
- Any added field fails, including executable overrides, duplicate keys and
  reordered fields.
- The four values are semantically bound to the frozen record.

Unchanged: the record version (3), migration (none), settings support
(none), and every other validation.

## Regressions

`apps/web/tests/intake-persisted.test.mjs`, frozen-intent matrix, two new
cases built from real stored unconfirmed bytes:
- `body with an added model override`
  (`settings: {model: "other-model"}`);
- `body with an added permission-policy override`
  (`settings: {permission_policy_ref: "policy:other"}`).

Each case goes through the existing quarantine helper, which checks:
- the record is unreadable and excluded from the snapshot and `get`;
- no Hide and no prune effect;
- a stale save is refused;
- `send` with the caller's stale, undamaged copy is refused;
- the bytes are unchanged.

The helper now also counts `client.submit` calls through a wrapper and
asserts **zero**, in addition to the fake server's request count. Zero POST
therefore does not depend on how the fake server treats `settings`.

## Checks (direct literal commands; native tool timestamps are UTC)

1. **Before the fix** (new cases added, validator unchanged),
   `node --test apps/web/tests/*.test.mjs` with the original standard
   reporter: `Exit code 1`, TAP `tests 64, pass 61, fail 3`.
   - The 3 failures are the two override cases plus their parent test.
   - The middle of the output was truncated by the tool.
2. **On the final source**, all succeeded. The tool reports no numeric exit
   code on success, so none is claimed.
   - `oxfmt --write`: 41 files.
   - `node --test apps/web/tests/*.test.mjs`: TAP `tests 64, pass 64, fail 0,
     cancelled 0, skipped 0, todo 0`, duration_ms 333.8.
     - That is 39 top-level tests plus 25 cases: accepted damage 15, frozen
       intent 10.
   - `tsc --noEmit`: no output.
   - `oxlint`: no output.
   - `oxfmt --check`: clean, 41 files.
   - `vite build apps/web`: 92 modules, built in 143 ms. The same 15
     third-party `"use client"` notices appeared.
   - `cargo fmt --check`: no output.
   - `cargo test`: **49 passed**, 0 failed/ignored/filtered, 17 summaries,
     14 non-empty binaries. The usual non-fatal Xcode/xcrun cache warnings
     appeared in captured output (native stdout field, empty stderr). No Rust input changed.
   - `cargo clippy --all-targets -- -D warnings`: finished.
   - `python3 agent-workspace-plan/tools/check_plan.py`, after the docs:
     PASSED (30 / 53 / 25 / 3).

**Denials:** none new. The two earlier ones remain abandoned and were not
retried:
- `--test-reporter=dot` (`toolu_01WfuuhLYQ9JDT1VcybcndnH`) required approval
  and was never executed.
- `git status` (`toolu_01J3VWPyhNpvtQqzWP9DTNuS`) failed with exit 128
  reading `~/.gitconfig`.

## Limits

- **Module-level proof only.** The coordinator's browser checkpoint on
  `60e9875` covered the receipt and state cases only, not body settings. A
  focused browser smoke on this final build (a body with added settings plus
  a malformed receipt, with a valid control) is for the coordinator. This
  repair claims no browser result.
- **Still open:** mobile, physical offline, native dispatch/ownership,
  SSE/reconciliation, Linux and the full M0/M1 gates.

## Coordinator archive

Native PID34378 completed and was reaped, wrapper exit0, 115.611 seconds.
Terminal success reports no new permission denials. The coordinator made
no implementation/test edits. [Commands/results](body-check-results.json),
[provenance/invocation metadata](body-provenance.json), and the
[two-file source manifest](body-source-files.sha256) preserve the actual run.
Manifest SHA-256: `ed6d572236a27ae1f232ce44faf24de99e3f846e1944895f054180c6b26ce711`.
Final Node result: `toolu_012PFxCkD2C64PK2nUhxNHb6`, 2026-10-23T23:59:33.618Z,
64 passed. Rust full output is archived byte-for-byte under
[body-checks/rust-tests-full.txt](body-checks/rust-tests-full.txt); the index
records its hash and the complete49-pass summary. Successful native tool fields
are preserved without inventing numeric exit codes.

## Subsequent coordinator browser smoke

The coordinator committed the implementation as `8a552c9d1541d27dbd2de72678371ba6e4fc9298`
and ran [focused desktop browser QA](browser-body-smoke.md) on that build after
the native writer stopped. Fifteen corrupt records, including both settings
additions, remained unreadable and byte-identical; no invalid POST, accepted row
or destructive control was observed. A valid Send stored a real receipt and
survived reload; valid Hide worked. Console capture was empty. Raw synthetic
snapshots and hashes are archived separately from transcribed UI observations.
This adds browser evidence to the module proof above; Sol final review and all
broader gates remain pending. No source edit was made during browser QA.
