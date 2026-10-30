# Current status

Updated 2026-10-24 UTC. Markhor: `https://github.com/zainzafar90/zenro.git`.
Active branch `phase/m1`, created by the coordinator from reviewed phase/m0 HEAD
`27d8f912ac3b7b4adee1eb6e6d51ff8a84858d38`; phase/m0 is preserved. Local commits
only, made by the coordinator. No push, merge, deployment, or auth/billing change.

## Current: M1-04 INTAKE-06 body-binding fix, pending Sol re-review (not accepted)

Sol re-reviewed `60e9875`. The receipt and state cases are closed, but one P2
remained: a saved body accepted extra `settings` (a model or
permission-policy override), and retry POSTed it
([review-60e9875.md](../evidence/m1-04/review-60e9875.md)). Native session
`eb931c41` fixed this on HEAD `60e9875`.
- `bodyMatches` now requires the stored body to equal, byte for byte, the
  four-field body `freezeIntent` emits from the record.
- Two override regressions failed before the fix (61/64, exit 1).
- Their quarantine helper now counts `client.submit` calls directly and
  asserts zero.

Final source:
- Node **64/64** (39 tests + 25 cases);
- tsc, oxlint, oxfmt and Vite (92 modules) succeeded;
- Rust **49/49** (17 summaries, 14 non-empty binaries), fmt and Clippy
  succeeded on unchanged Rust inputs;
- plan checker passed.

Native run completed (PID34378 reaped, wrapper exit0). No new denials.
The builder did not invoke Git or run a browser. Coordinator Git/evidence
operations follow after the writer stopped.
**Coordinator browser smoke, 2026-10-24 UTC:** committed `8a552c9` loaded the
final build. Both added-settings bodies and prior receipt/state cases remain
unreadable across reload/connect; all15 protected raw strings were byte-identical
in3 snapshots. Zero POSTs before explicit Send; one valid pending control stored
HTTP201/#1, survived reload and was then hidden. No invalid controls/accepted rows;
console warn/error capture100 returned `[]`. Tests, fixture tokens and storage were
synthetic; other targets untouched, previous selected target restored. Only owned
servers stopped; ports4173/7410/7411/7412 have no listeners. No implementation
changed during QA. [Observed results and limits](../evidence/m1-04/browser-body-smoke.md).

Evidence: [body-binding-repair.md](../evidence/m1-04/body-binding-repair.md),
[captured checks](../evidence/m1-04/body-check-results.json) and
[source hashes](../evidence/m1-04/body-source-files.sha256).

**Next:**
1. Sol final re-review of implementation `8a552c9d1541d27dbd2de72678371ba6e4fc9298`
   and the subsequent documentation/evidence-only checkpoint; acceptance held.
2. After bounded acceptance and a coordinator assignment, M1-02's first ownership/
   lifetime slice; no live dispatch implied.

All mobile, physical-offline, native, SSE, ownership, reconciliation, Linux and
M0/M1 gates remain open.

## Previous: M1-04 INTAKE-06 fix implemented, pending Sol re-review (not accepted)

Verified 2026-10-23 UTC. Native session `eb931c41` resumed on clean HEAD
`5e85bee` under the user-restored login. The coordinator's `auth status` was
`loggedIn:true` in the normal context and `false` in the restricted executor;
the mechanism is not established. Tools ran normally in this turn.

The builder implemented the persisted-record validation repair in
`pending-store.ts`:
- typed nullable fields;
- key binding;
- frozen body versus record;
- for accepted records, a complete receipt bound to command, conversation,
  kind and fingerprint.

Invalid records are unreadable, with bytes untouched and no list, send, Hide
or prune effect. New `intake-persisted.test.mjs` regressions failed before the
fix (exit 1). Partial accepted fixtures were corrected.

Initial repair pass (superseded by the follow-up below):
- Node **60/60** (39 tests + 21 cases); Rust **49/49** (14 non-empty binaries);
- tsc, oxlint, oxfmt, Vite (92 modules), Rust fmt and Clippy succeeded.

**Follow-up guard (same session).** A coordinator review found that the
receipt branch did not require `state === "accepted"`. That is now fixed, with
two regressions (unknown or missing state plus a matching receipt) that failed
before the guard (59/62, exit 1).
- Final Node: **62/62** (39 tests + 23 cases); tsc, oxlint, oxfmt and Vite
  succeeded.
- Rust inputs are unchanged, so the first pass's captured 49/49, Clippy and fmt
  are reused, not re-run.

One optional compact-reporter rerun was denied and not retried. The first
pass's final `git status` failed (exit 128: the sandbox blocked reading
`~/.gitconfig`); the native builder did not invoke Git again. The coordinator resolved the auth
mismatch with the same CLI and environment; the mechanism is not established. Proof is
module-level only; no browser run for this repair. A coordinator IAB check
seeding a damaged record is optional. Evidence:
[repair-intake-06.md](../evidence/m1-04/repair-intake-06.md),
[captured checks](../evidence/m1-04/repair-check-results.json) and
[six-file source manifest](../evidence/m1-04/repair-source-files.sha256).
Both native invocations completed and were reaped (PIDs 39022 and 73833);
Claude made every implementation/test edit. The coordinator archived evidence
and updated documentation after the writer stopped. Policy hash is unchanged.

**Next:**
1. Sol re-review of the local repair commit (base `5e85bee`); acceptance held.
2. Optional IAB damaged-record check; this repair has module-level evidence only.

All mobile, physical-offline, native, SSE, ownership, reconciliation, Linux
and M0/M1 gates remain unverified. No M1-02 work started.

## Previous: M1-04 tested checkpoint; acceptance held for P2

Source checkpoint `3109acae946846e09d2d850bc0918445797e807f` contains the
bounded browser intake, D33 environment binding and loopback fault fixture.
Claude Code 2.1.309 session `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37` remains
the sole implementation writer.

Final captured results: **34 Node / 49 Rust tests passed**, TypeScript, oxlint,
oxfmt, direct Vite build, Rust fmt and direct Clippy passed. All 44 changed
source/test/example hashes match the committed checkpoint. The coordinator's
actual desktop UI checks exercised lost-reply replay with an identical frozen
receipt, payload conflict, pending identity/draft across reload, simulated
disconnect recovery without automatic POST, server ordering, slow/late replies,
target isolation and keyboard send. No native execution was claimed.

The parent authorized this documentation-only evidence follow-up after the final
native continuation failed `authentication_failed` before any tools ran.
No authentication retry, policy change, implementation edit or new runtime test
was performed for the follow-up. QA servers stopped and temporary tabs closed.

**Hold acceptance:** Sol reviewed source `3109aca` and found one P2: persisted
accepted records can carry malformed, missing or mismatched receipts, allowing
a recovery crash or unsupported accepted/discardable state. This is a static
finding, not independently reproduced or fixed here. Only prior bounded intake
(`c8fcff3`) and CORS (`85e9028`) are accepted.
Mobile layout, physical-device/offline behavior, native dispatch/ownership,
SSE/reconciliation, Linux/auth and full M0/M0-05/M1 gates remain unverified.

Evidence: [verification](../evidence/m1-04/verification.md),
[browser observations](../evidence/m1-04/browser-qa.md),
[native blocker](../evidence/m1-04/native-blocker.md).

**Next:** once the user restores Claude's existing permitted login and supplies
restoration evidence, assign the persisted-record validator repair and malformed/
missing/mismatched receipt regressions to the same native builder. Preserve invalid
raw records as unreadable without send/Hide/prune effects, then rerun approved
checks and obtain Sol re-review. Do not retry or alter authentication now.
[Review](../evidence/m1-04/review-3109aca.md) and
[repair handoff](../evidence/m1-04/review-disposition-3109aca.md).
No M1-02 ownership/dispatch assignment starts in this evidence-only follow-up.

## Previous: INTAKE-02 CORS backend (since accepted); browser half was then blocked on scope

The following is historical. Its scope blocker and pending CORS review were
resolved before source checkpoint `3109aca`; current status is above.

**Bounded acceptance.** Sol reviewed `c8fcff3` and found no P1/P2. The
coordinator and root accepted **only** the bounded durable-intake slice; this
is not full M1-01, M1, M0 or M0-05, native ownership or Linux. The review is
archived verbatim in [review-c8fcff3.md](../evidence/m1-01/review-c8fcff3.md),
with separate provenance. Its P3 (the stale PROTOCOL §10 heading) is fixed.

**INTAKE-02 backend.** Built from HEAD `c8fcff3` by session eb931c41:
- Strict CORS in `crates/intake/src/http/cors.rs`: the exact origin
  allow-list, preflight without a bearer token, route/method/header limits,
  the grant on success and error replies, no grant for disallowed origins, and
  `Vary` handling.
- Final run: `cargo test` 43/43 passed (6 new CORS tests plus the 37) across
  12 integration binaries. Clippy `-D warnings`, fmt `--check` and the plan
  checker all passed.
- Evidence: [cors-backend.md](../evidence/m1-01/cors-backend.md). Not accepted
  until Sol reviews it.

**BLOCKED:** the browser client half of INTAKE-02 under M1-04. The temporary
policy does not allow `apps/web/**` edits, Node commands, or evidence outside
M1-01. The parent forbade extra grants and none were requested. This waits on
a parent scope decision.

**Next task:**
1. Sol reviews the CORS backend.
2. Once the parent grants scope, build the browser send/retry/query client:
   pending identity across reload, receipt accepted/queued kept distinct from
   running/completed, and unsent drafts that never auto-submit.
3. Then a separately bounded M1-02 runner/ownership assignment.

The M1-04 two-browser slice, native dispatch/ownership, Linux, auth and the
M0/M0-05 gates remain open.

## Earlier: M1-01 intake verified locally (superseded by the bounded acceptance above)

First real build, 2026-10-23 UTC, session eb931c41. It ran from starting HEAD
`24bb835` (source `8a0421d`) plus the uncommitted `open_guard` type-alias fix:
- `CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo test --manifest-path
  crates/intake/Cargo.toml`: exit 0, **37/37 passed** across 9 integration
  binaries.
- Clippy `--all-targets -- -D warnings`: exit 0, after fixing one genuine
  `type_complexity` lint in a test helper with type aliases.
- fmt `--check`: exit 0. Plan checker: passed.
- Temporary user-approved policy changes: the canonical cache write path, and
  read access to the tempfile fixture directories. No Xcode cache exception
  (its warnings are non-fatal).
- Earlier attempts are recorded as history: one exit-101 fixture-read EPERM,
  one coordinator-interrupted run, and a reverted temp-dir workaround that went
  against the stop rule.

Evidence: [verified-build-24bb835.md](../evidence/m1-01/verified-build-24bb835.md).

This is intake-scope evidence only, and nothing is accepted before Sol review.
T08/T45 stay partial beyond intake. The CORS/browser, dispatch/owner/native,
Linux, auth and M0/M0-05 gates are open.

**Next task:**
1. Sol reviews the verified slice.
2. Then INTAKE-02 CORS/browser integration.
3. Then a separately bounded runner/dispatch assignment.

The two "Next task" lists further down, and their earlier build-blocker
notes, are superseded history.

## Earlier M1-01 checkpoints (historical; source was uncompiled then)

Native Claude 2.1.309 session eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37 (sole writer,
D31) built `crates/intake`. It is Rust/Tokio/axum with real SQLite WAL.
- One `BEGIN IMMEDIATE` transaction accepts a command. Within it:
  - The ID and server fingerprint resolve first.
  - Unsupported steer/interrupt is rejected and never queued.
  - The effective config snapshot is frozen.
  - The journal event, immutable receipt, ordered queue row and projection are
    written.
  - The ack is sent after COMMIT.
- Queue-next appends from the same observed revision are both ordered.
- An identical ID+intent replays the frozen receipt; a changed intent is a 409
  conflict.
- The open guard refuses foreign, newer or other-environment databases
  unchanged.
- The T28 projection catches up on the tail or fully rebuilds, and never reads
  past the watermark.
- The HTTP boundary is loopback-only and authenticated (origin, size, schema;
  a submitted device_id cannot authorize).

Contract: PROTOCOL §10 / D32. Sol's three P2 findings (open-before-validate,
kind-before-identity, a weak lost-reply test) have regression tests and fixes.

Pass 3 (code-only):
- Statement-abort failure tests are renamed accurately, and a real deferred-FK
  COMMIT-failure test was added at the store and HTTP layers.
- `http_boundary.rs` was split into validation (`http_boundary.rs`) and
  durability (`http_durability.rs`); every file is now ≤197 lines.
- Coordinator-observed provenance is in `evidence/m1-01/native-builder.json`.
- Final pass-3 checks: `cargo fmt` then `cargo fmt --check` exit 0 (no diff);
  plan checker PASSED (30/53/25/3).

Pass 4, a source correction committed after `3b27c73` by the same session
eb931c41:
- Sol's static P2 is accepted and fixed: the existing-database preflight opened
  `READ_WRITE` and could recover a hot rollback journal.
- The preflight is now `READ_ONLY`, and any inspection failure is a refusal
  with no writable retry.
- The open-guard test fingerprint is read-only.
- New unrun tests: a child-process hot-journal fixture checked byte-for-byte,
  and refusal of a non-SQLite file.
- Disposition, separately attributed:
  [review-disposition-3b27c73.md](../evidence/m1-01/review-disposition-3b27c73.md).
- The finding was not runtime-reproduced.

Pass 5 (user-approved build on `8a0421d`):
- `CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo test --manifest-path
  crates/intake/Cargo.toml` ran once and exited 101 before compiling.
- Cargo attempted the index refresh and reported one download, then hit OS
  filesystem EPERM creating `…/cargo-home/registry/cache/…`.
- Coordinator read-only metadata checks: `/tmp` resolves to `/private/tmp`; the
  run directory exists; `cargo-home` and all its descendants do not exist.
- The root cause is **unresolved**. The `/tmp`→`/private/tmp` idea is an
  unverified hypothesis.
- 0 compiled, 0 tests executed, Clippy not run. It was stopped with no retry
  or alternate route.
- Details: [build-attempt-8a0421d.md](../evidence/m1-01/build-attempt-8a0421d.md).

**Earlier history:** the pass-1 `cargo test` failed before compiling, because
the sandbox denied the `~/.cargo` cache. Its `| tail` pipeline masked the exit
code. The temporary-cache command was then denied pending approval; that
approval has since been given, and the command was used in pass 5 above.

**Current:** no Rust test has executed or passed; the 37 test attributes are
unexecuted. Source is at `8a0421d`. Build commands run directly, with no
pipeline. T06/T07/
T08/T28/T45 stay `not_run`. No dispatch, owner, native adapter or provider call
exists. No CORS preflight, so this is not a usable two-browser slice. Settings
mutation is not journaled. Details, the commands run, denials, limits and
rollback are in [evidence/m1-01/README.md](../evidence/m1-01/README.md); debt is
INTAKE-01..05.

**Next task: STOPPED pending parent/user disposition** of the cache EPERM. No
policy or path change and no further build attempt happens until it is decided.
Any later build is a separate, explicitly authorized effect. After that:
1. Run `cargo test`, Clippy `--all-targets -- -D warnings` and fmt `--check`
   directly.
2. Fix real failures within this slice and record the actual counts.
3. Sol re-reviews.
4. Then CORS/browser client integration (INTAKE-02) and a separately bounded
   runner/dispatch assignment.

## Previous phase/m0 handoff (historical)

Phase/m0 was based on 0aa1c016d285b0b55b4fbe30ad14ef1818731dfb; latest code
checkpoint `a938e43`, executed app-server source `c24f1ed`.

D31 records the user's workflow adjustment: Claude Code is the primary builder,
Sol reviews, coordinator assigns. [Basic requirements](../../BASIC_REQUIREMENTS.md)
is the short entry point; the complete plan, stack and acceptance requirements
remain intact. Reliable slow-link queuing is the priority. Pi is deferred in
current scope, not permanently rejected. No more UI/probe scaffolding by default.

This writer stops after the safe checkpoint. No M1 implementation or phase/m1
branch was started. Coordinator reviews this exact final phase/m0 HEAD, selects
and records the phase/m1 base, then transfers sole writing to Claude. Preserve all
historical branches/commits. A phase name never implies passed dependencies.

## Latest native Mac app-server attempt — unknown

D30 permitted installed Codex 0.164.0 with existing native ChatGPT login, one fresh
thread and one synthetic no-tool turn. Source was committed before live dispatch
at c24f1ede9f2cd20e0e51ba7ed5784d7667d460a6. Native preflight succeeded; initialize,
thread/start and turn/start intents were synced. Scratch cwd was fresh/empty and
remained empty. Per-thread project_doc_max_bytes0 suppresses repository discovery
only; inherited global/skills/MCP context was not excluded or measured.

Stdout-correlated thread ID, retained by the turn intent:
`01a1699f-2b6b-77b0-a28f-133619973e35`.
One turn was sent; the harness exited1 during cleanup. wait(timeout=3) timed out;
os.killpg(pgid,0) then raised PermissionError errno 1. The in-memory stdout/events,
original active-flow stop reason, native exit and PID/PGID were not saved. This
was an OS error, not an automatic-review rejection or demonstrated auth denial.

Read-only inspection of only that native rollout matched cwd/version and showed
native task_started/turn `01a1699f-2ba6-7923-b72c-bb82c4df928e`, user item, and no
terminal record. That turn ID comes from store recovery, not captured stdout.
Provider nonexecution is not proved. **No resend, resume or additional live call.**

Current lsof inspection (exit 0) found no process with the exact scratch cwd.
Detached descendants cannot be excluded; original group cleanup is unverified.
Quarantine this native thread/turn; never make it queue eligible from this evidence.
No native process is intentionally retained. Prior M0-04 fixture servers on4173-
4175 were already stopped at their checkpoint. No builder process was launched.

The small post-run fix now syncs observations before cleanup and records cleanup
errors as unknown.21 offline tests pass (4.352s); no native rerun validates it.
Read-only reviewer found no blocking issue in the bounded fix; reviewer ran no
provider/tests. Plan checker passes 30 requirements/53 scenarios/25 tickets/3
adapters; git diff check clean. These are fixture/consistency checks, not acceptance.

Exact commands, immutable schema/source hashes, actual failed attempt and limits:
[evidence/m0-02-mac/appserver-checkpoint.md](../evidence/m0-02-mac/appserver-checkpoint.md).
`result.recovered.json` is explicitly reconstructed, never a fabricated stdout
capture. Unsupported/unexecuted outcomes stay unpassed.

## Prior bounded evidence retained

- Original31-file plan import 004c10f;30/30 original manifest hashes matched. Root
  discovery 8f7a031; M0-01 packet a9ea218; source maps 50a5855/53310c8. Static targeted
  inspection is distinguished from URL/license/schema pins and upstream tests.
- M0-03 bounded fixture accepted at e5e74b2; P3 EOF regression 2fe7b44.20 tests/fmt/
  Clippy/checker previously reproduced by independent review. Full T06/T14/T19
  remain not_run; FIXTURE-01 controlled-crash/in-place-store limit remains open.
- M0-04 partial baseline 0aa1c01: seeded F1-F3,50k messages/250k events, separate
 50MB blob, paged/block-virtualized React desktop/narrow-mobile baseline. Counts/
  hashes reproduced; five prepends had zero pixel anchor shift; limited production
  browser/screenshot evidence retained. Full T22/T24/T25 remain not_run. No queue
  or native adapter exists there. See evidence/m0-04/README.md for measurements
  and explicit unverified workloads; no more UI work was performed here.
- Earlier native Codex CLI probe at c64759b succeeded once: thread
  01a1698c-8b9f-7d42-ad54-1b56c91af2cc, exact MARKHOR_OK, exit 0,10.1s; stdout omitted
  turn ID. Native reported31,904 input/7 output tokens from inherited context.
  This prior CLI success is separate from the unknown public app-server attempt.

Installed Mac pins remain Claude 2.1.309, Codex 0.164.0, selected OpenCode 2.0.32.
All45 full adapter-capability results remain unknown/not live-tested. Native CLI
login observations are not SDK subscription-embedding or remote-host auth proof.
No credential values/files/config were read by these probe wrappers; the unchanged
native tools used their own existing stores normally. No API billing fallback.

## Claude static review archived, contracts not frozen

Supplied redacted reports from native Claude 2.1.309 session
191ee531-3ddd-4bfd-ac07-e0ee159f74cf are archived unchanged with hashes under
`evidence/native-claude-review/`. Tools-disabled review succeeded once on 9519c976;
no review resume, source execution or acceptance pass. It did not inspect the
newer app-server implementation. See separately attributed coordinator triage.

M0-05 questions for the build: concurrent append revision policy (T08), immutable
receipt versus mutable status, submitted-payload identity/default snapshots and
same-ID concurrent duplicates. Later control-delivery uncertainty and owner-tree
containment remain explicit. The unbound fixture counterexample required an
external second submission; it is not demonstrated automatic controller resend
and does not reopen accepted M0-03. No report proposals were silently implemented.

## Unresolved gates and next bounded build task

M0-01/T01 blocked overall; no authorized Linux ARM64 host exists. M0-02 remains
blocked_on_dependencies/in_progress; T02/T03/T04/T05 full scenarios not_run.
No retained app-server terminal, read/resume/steer/cancel, native permissions,
slow-link queue/reconnect or Linux process containment proof. Full M0-03/M0-04
acceptance and M0-05 freeze remain incomplete. These are visible gaps, not waived
or completed because the user wants implementation progress.

(Historical; now in progress on phase/m1, see Current above.) Coordinator's next task for Claude: on the selected phase/m1 base, resolve only
M0-05's append/fingerprint/frozen-receipt rules needed by **M1-01 durable SQLite
intake**, then implement concurrent duplicate/distinct-client/lost-response
behavior tests under original requirements. Observe one durable command/receipt
per identity, stable effective config and server acceptance order; changed payload
under an accepted ID conflicts. No native dispatch or automatic uncertain resend
in that first small commit. Sol reviews it before the next runner/UI integration.

The first usable vertical slice stays one permitted native Claude CLI conversation,
two browser clients, durable queued sends and reconnect under original M1/M2 plan.
Use existing native login route, never assume SDK auth or switch billing. Later
assignments add owner/dispatch/control/recovery evidence; slow-link injection is at
app/test boundaries. Current writer does not start that build or a new provider.
