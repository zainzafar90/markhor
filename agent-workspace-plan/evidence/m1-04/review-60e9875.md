# INTAKE-06 repair re-review

Reviewed clean `phase/m1` commit
`60e987577bca301fa6d16fff8599f892820e2135`, base
`5e85beee4694d1b34ba7fda37546ac0dd357559d`, in
`/Users/zainzafar/projects/fun/zenro`.

**Hold bounded acceptance for one remaining P2 in frozen-body validation.**
The original malformed-receipt rendering defect is closed; this follow-up
does not reopen the accepted backend/CORS slices or establish broad M1 gates.

## P2 — body validation permits added settings to change the queued intent

`apps/web/src/intake/pending-store.ts:55-64` verifies four parsed body fields,
but accepts extra fields. Start with a valid saved unconfirmed record and add
only `settings: {model: "other-model"}` or
`settings: {permission_policy_ref: "policy:other"}` to its body. Leave the
record's ID, key, text, environment and fingerprint untouched. It remains
listable, is not reported unreadable, and retry sends the altered body.

I independently reproduced both cases using the real store/submission modules
and a local client stub, with **zero network calls**. Even a stale undamaged
caller copy picks up the corrupted stored body through merge/save, and the
submit stub is called once with the added override.

The production consequence follows from the unchanged Rust source: settings
are recognized, included in the server fingerprint and frozen into the queue
snapshot (`crates/intake/src/submit.rs:140-147`,
`src/store/accept.rs:67-77`). The client's receipt mismatch is detected only
after acceptance (`apps/web/src/intake/submission.ts:130-141`). Thus later
conflict detection does not prevent altered work entering the durable queue.
No real-server or native execution was run for this reproduction.

Smallest fix: this record version's body must contain exactly the four fields
emitted by `freezeIntent`, or otherwise prove that every intent-bearing field
matches the frozen envelope before any send. Add model/policy additions to
the quarantine regression matrix: unreadable notice, unchanged bytes, refused
stale save/send, no request, no Hide/prune effect. The test helper server
currently ignores settings, so its existing happy-path behavior cannot prove
this boundary. Two independent static reviewers corroborated the finding.

## What the repair closes

`pending-store.ts:76-91` now checks typed nullable fields, storage key/body
binding, explicit accepted state, complete receipt/snapshot fields and
receipt command/conversation/kind/fingerprint equality. Empty, missing,
mismatched and invalid-state records are excluded before the render path.
`save:147-154` refuses unreadable stored bytes and invalid merged output;
Hide re-reads the stored copy, and prune operates on validated records only.

The regressions meaningfully exercise snapshot/list/get exclusion, stale
save/send refusal without a request, Hide/prune preservation, raw byte
equality and valid accepted/retention controls. Partial accepted fixtures were
corrected rather than weakening assertions. These tested cases passed.

## Checks and evidence

- Independently executed the authorized direct Node suite: **62 passed,
  zero failed/cancelled/skipped/todo**, exit 0. This includes 39 top-level
  tests and 23 subcases. No test rerun was needed after that result.
- Independently ran the local no-network body-binding demonstration above.
  `body-binding-repro.mjs` and `body-binding-repro-result.json` preserve it.
- All six changed source/test files match the committed source manifest.
  All **63 checked archive/manifest artifacts** match their hashes; both raw
  native log hashes match. All **25 indexed command/results** match the raw
  tool records and archived successful stdout/stderr bytes.
- The final captured native Node result is 62/62. Captured TypeScript,
  lint, format, Vite and plan checks report success. Native successful tool
  metadata does not contain numeric exit codes; none are invented here.
- Captured Rust output confirms **49 passed**, 17 summaries / 14 nonempty
  binaries and zero failed/ignored/filtered. Rust was not independently
  rerun; its Git tree is unchanged at
  `f6d907a1286b0acfe72f085734a137b3a31eaf65`.
- Implementation/test whitespace check passes. Whole-commit whitespace
  checking reports trailing whitespace in verbatim archived output, not in
  implementation/tests; those raw bytes should stay intact.

`evidence-verification.json` and `independent-checks.json` record these scoped
checks. Existing denied compact-reporter and native Git attempts were not
retried or worked around. No implementation edit, permission/auth change,
credential read, push, provider or browser execution was performed.

## Remaining browser evidence

No fresh browser runtime run exists for this repair, and none was executed
here. After the body fix, the smallest useful smoke check seeds one malformed
accepted receipt and one body with added settings, reloads, and confirms the
unreadable warning, no render crash/accepted label, no destructive controls or
POST, original bytes retained, plus a valid accepted-record control. Prior
desktop QA is evidence for the previous source only. Mobile, physical offline,
native dispatch/ownership, SSE/reconciliation, Linux and full M0/M1 gates remain
open. Next task stays the small INTAKE-06 validation/regression correction.
