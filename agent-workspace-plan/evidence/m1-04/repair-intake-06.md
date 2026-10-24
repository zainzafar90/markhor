# INTAKE-06 repair: persisted record validation (builder, 2026-10-23 UTC)

**Status: fix implemented, pending Sol re-review. NOT accepted.** The original
finding is unchanged in [review-3109aca.md](review-3109aca.md) and
[review-disposition-3109aca.md](review-disposition-3109aca.md).

## Context

- Writer: native Claude Code 2.1.309 session
  `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37` (`claude-opus-5-5`), sole
  implementation writer.
- Source base: clean `phase/m1` HEAD
  `5e85beee4694d1b34ba7fda37546ac0dd357559d`. Implementation source was
  byte-identical to `3109aca`. No commit, branch or rebase by the builder.
- **Auth context, as reported by the coordinator:** read-only `auth status`
  with the exact CLI, in the approved normal macOS context, returned
  `loggedIn:true`, `authMethod:claude.ai`, `apiProvider:firstParty`. The same
  sanitized environment and binary in the restricted outer executor returned
  `false`. The underlying access mechanism is **not established**.
- **This turn:** the resumed session ran tools normally, so the earlier
  `authentication_failed` ([native-blocker.md](native-blocker.md)) did not
  recur here. No auth, settings, credential, policy or billing change was made.
  Policy SHA-256 is still `f875954d…1959`; it was not touched.

## Change (bounded to the persisted-record boundary)

`apps/web/src/intake/pending-store.ts`. The validator stays inside the store
module, because modules the Node tests import cannot have runtime relative
imports. It mirrors `intake-api`'s `parseAccepted` field list rather than
importing it.

A stored record is trusted only if all of the following hold:
- **Field types.** Every field has its type: strings, finite `createdAt`,
  string arrays for the attempt sets, and `problem`/`status` strictly
  `string | null`.
- **Key.** It lives under its own key (`targetKey` + `commandId`).
- **Frozen body.** It parses to this `command_id`, the only frozen kind
  (`queue_next`), this `text` and `expected_environment_id === environmentId`.
- **Receipt by state.**
  - `unconfirmed`/`conflict` require `receipt: null`.
  - `accepted` requires a complete receipt, every field typed, nested
    `snapshot` included. Its `command_id`, `conversation_id`, `kind` and
    `fingerprint` must equal the frozen intent's.
  - Receipts carry no environment. The reply's `environment_id` is checked
    before acceptance (`submission.ts`, unchanged), and the frozen body binds
    the record's environment.

Anything else is `unreadable`:
- **Kept.** Its raw bytes are left as they are and it is reported in
  `unreadable()`.
- **Never acted on.** It is never returned by `list`/`get`, so it is never
  rendered, hidden or pruned.
- **`save` refuses** to overwrite an unreadable stored copy, so `send`/`check`
  fail before any POST and leave the bytes alone. `save` also refuses to write
  a merged record that would itself be invalid.

Unchanged: refusals stay unconfirmed. Only a matching receipt or a proven
conflict settles a command. Hide still judges the stored copy. The record
format stays version 3, with no migration or new storage framework.
`pending-list.tsx` is unchanged. Its `receipt.snapshot.model` read is reached
only for records `list` returned, which are now validated.

**Tests.** The new `apps/web/tests/intake-persisted.test.mjs` starts from
records the real flow stored. Each damaged case checks:
- `takeSnapshot` (the view's only input) gives `list: []` and
  `unreadable: [id]`;
- `get` returns null;
- Hide is refused;
- prune keeps the record;
- `save` and `send` reject, and no request is made;
- the bytes are unchanged.

The cases:
- **Accepted records, 13 cases:** empty, missing or null receipt; no
  snapshot; non-string `model`; string `queue_position`; another command's,
  conversation's, kind's or intent's receipt; non-string or missing
  `problem`; non-string `status`.
- **Frozen-intent records, 8 cases:** body naming another command ID, other
  text or another kind; record bound to another environment; record for
  another target; unconfirmed or conflict record carrying a receipt;
  non-string body.
- **Misplaced key:** a copy under another command's key is unreadable, not a
  duplicate.
- **Retention:** the oldest damaged accepted record survives prune while
  valid history is still trimmed.
- **Control:** a really accepted record is listed with its full receipt and
  can be hidden.

**Fixtures corrected.** The new `fullReceipt`/`acceptedRecord` helpers in
`tests/helpers/fakes.mjs` (the fake server uses the same receipt builder)
replace partial accepted fixtures in three files:
- `intake-storage` retention;
- `intake-crosstab` Hide;
- `intake-target-queue` rows.

## Checks actually run (direct commands, this pass)

1. **Before the fix** (new tests and helpers written, source unchanged):
   `node --test apps/web/tests/*.test.mjs` failed. The tool reported
   `Exit code 1`.
   - Visible failures include `empty receipt` and `another command's receipt`,
     each listed as `state: 'accepted'` with `unreadable: []`.
   - The output was truncated by the tool, so the per-case outcome of the
     other cases is not captured.
2. **Denied:** a compact rerun to capture those counts,
   `NODE_DISABLE_COMPILE_CACHE=1 /Users/zainzafar/.hermes/node/bin/node --test --test-reporter=dot apps/web/tests/*.test.mjs`,
   was denied with "This command requires approval" (no approval surface).
   It was not retried and no alternative was used.
3. **On the initial repair source** (before the follow-up guard), all succeeded. The tool returns no numeric exit
   code on success, so none is claimed.
   - `oxfmt --write`, then `--check`: clean, 41 files.
   - `tsc --noEmit --project apps/web/tsconfig.json`: no output.
   - `oxlint`: no output (0 warnings).
   - `node --test apps/web/tests/*.test.mjs`: TAP `tests 60, pass 60, fail 0,
     cancelled 0, skipped 0, todo 0`, duration_ms 325.9.
     - That is 39 top-level tests plus 21 subtest cases. By file: crosstab 4,
       environment 4, fingerprint 2, persisted 5 (+21 cases), storage 9,
       submission 9, target-queue 6.
   - `vite build apps/web`: 92 modules, built in 150 ms. The same 15
     third-party `"use client"` notices appeared.
   - `cargo fmt --check`: no output.
   - `cargo test` (full output, stderr not suppressed): **49 passed**, 0
     failed/ignored/filtered, across 14 non-empty binaries. Native
     Xcode/xcrun cache warnings appeared in captured output and are non-fatal,
     as before. The command did not redirect stderr; the native tool serialized
     the warnings in its stdout field with an empty stderr field. Rust source
     is unchanged in this pass.
   - `cargo clippy --all-targets -- -D warnings`: finished.
   - `python3 agent-workspace-plan/tools/check_plan.py`, after these docs:
     PASSED (30 requirements / 53 scenarios / 25 tickets / 3 adapters).

## Follow-up: accepted-state guard (coordinator review, same session)

**Finding (read-only coordinator review of the first pass).** In
`isRecord`, after the `unconfirmed`/`conflict` branch, the receipt branch
did not require `state === "accepted"`. An otherwise valid v3 record with
`state: "garbage"` and a complete matching receipt therefore passed
validation and could reach `PendingList`'s state handling.

**Fix.** One guard: the receipt branch now begins with
`v.state === "accepted" &&`. No other validation or control changed.

**Regression.** `ACCEPTED_DAMAGE` in `intake-persisted.test.mjs` gains two
cases that start from the real stored accepted bytes and keep their
complete, matching receipt:
- `unknown state with a matching receipt` (`state: "garbage"`);
- `missing state with a matching receipt` (state removed).

Both go through the same helper as the other cases: unreadable, no listed
or accepted row, no Hide, no prune, `save`/`send` rejected with no request,
bytes unchanged.

**Checks in this follow-up.** These were direct literal commands. The tool
returns no numeric exit code on success, so none is claimed.
1. **Before the guard** (new cases added, validator unchanged):
   `node --test apps/web/tests/*.test.mjs` reported `Exit code 1` with TAP
   `tests 62, pass 59, fail 3`, i.e. the two new cases plus their parent
   test. `unknown state with a matching receipt` was visibly returned as a
   listed row. The middle of the output was truncated by the tool.
2. **After the guard:**
   - `oxfmt --write`: 41 files.
   - `node --test apps/web/tests/*.test.mjs`: TAP `tests 62, pass 62, fail 0,
     cancelled 0, skipped 0, todo 0`, duration_ms 328.3.
     - That is 39 top-level tests plus 23 subtest cases (accepted damage 15,
       frozen intent 8).
   - `tsc --noEmit`: no output.
   - `oxlint`: no output.
   - `oxfmt --check`: clean, 41 files.
   - `vite build apps/web`: 92 modules, built in 107 ms. The same 15
     third-party `"use client"` notices appeared.
   - `python3 agent-workspace-plan/tools/check_plan.py`, after these docs:
     PASSED (30 / 53 / 25 / 3).
3. **Rust: not re-run in this follow-up.** No Rust input changed. The proof
   is the first pass's full captured `cargo test` output: 49 passed, 0
   failed/ignored/filtered, 17 summaries, 14 non-empty binaries. Clippy and
   fmt-check also succeeded in that pass. The coordinator verified that
   capture read-only: 31559 bytes, SHA-256
   `c7726dd63d51b3f9191bfc2d3240f8ee0d865759f34dfd0f3d19935a5411f5c9`.

**Denials and failures, kept on record (none retried or worked around):**
1. The compact rerun with `--test-reporter=dot` (tool use
   `toolu_01WfuuhLYQ9JDT1VcybcndnH`) required approval. It was not executed
   and was abandoned.
2. The first pass's final `git status --short` (tool use
   `toolu_01J3VWPyhNpvtQqzWP9DTNuS`) failed with exit 128. The sandbox
   blocked reading `/Users/zainzafar/.gitconfig`. The native builder did not
   invoke Git again; the coordinator handles authorized local Git operations.

**Auth context.** The coordinator resolved the earlier mismatch using the
exact same CLI and environment in the normal approved macOS context. The
underlying access mechanism is still not established.

## Coordinator evidence archive

Both native processes completed and were reaped: PID 39022 (first repair,
wrapper exit 0, 518.812 seconds) and PID 73833 (guard follow-up, wrapper exit 0,
59.468 seconds). Their native terminal records report success; this does not
erase the abandoned reporter denial or Git read failure. No source/test edit
followed the final 62-test run. The coordinator made documentation/evidence
updates only after the builder stopped.

- [Exact commands and result index](repair-check-results.json): 25 captured
  Bash results, including red regressions, final checks and abandoned failures.
- [Provenance](repair-provenance.json): original native JSONL hashes, unchanged
  policy hash, invocation/process/completion metadata, filtered auth-context
  metadata and per-artifact hashes. No credentials or unrelated files copied.
- [Changed source/test hashes](repair-source-files.sha256): six files relative
  to `5e85bee`; manifest SHA-256
  `2333a619d4fa10400ce2484709481ae878f39adb076165524a7e5a547d1c70c1`.
- [Full Rust capture](repair-checks/rust-tests-full.txt): byte-for-byte original
  spooled output, 31559 bytes; SHA-256 `c7726dd63d51b3f9191bfc2d3240f8ee0d865759f34dfd0f3d19935a5411f5c9`.

The final Node run is tool `toolu_01BiNou7sZoNVbGArGwJbcKx`, result timestamp
2026-10-23T23:40:40.239Z: 62 passed, 0 failed. Rust's final run is
`toolu_01DRW7aerXrFED82z4qYmHvz`, result timestamp
2026-10-23T23:36:25.374Z: 49 passed. Its inputs are unchanged by the subsequent
web-only guard. Raw captures retain original ANSI/whitespace and OS-local dates;
verification dates above use the native transcript's UTC timestamps.

## Proof limits

- **Module-level proof only.** The tests show that invalid records never
  leave the store's `list`/`get` and that `takeSnapshot`, which feeds
  `PendingList`, receives them only as `unreadable`.
- **No browser runtime run.** No TSX render test exists (Node runs no JSX
  transform), and **no browser was run for this repair**. A coordinator IAB
  check could:
  1. seed a damaged v3 accepted record (e.g. `receipt:{}`) under its key;
  2. reload;
  3. observe the unreadable notice, no crash, and no Hide control.
- **Still unverified:** mobile, physical offline, two physical devices,
  native dispatch/ownership, SSE/reconciliation, Linux and the full
  M0/M0-05/M1 gates.
