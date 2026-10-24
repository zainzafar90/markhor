# Zenro browser intake review — 3109aca

Repository: `/Users/zainzafar/projects/fun/zenro`, `phase/m1`.
Reviewed commit: `3109acae946846e09d2d850bc0918445797e807f`.
Initial tree was clean. During review the coordinator added untracked factual
M1-04 evidence files; implementation source remained unchanged.

**Verdict: hold bounded browser-intake acceptance for one P2.** Prior accepted
durable-intake and CORS slices are unaffected. No overall M1/M0 acceptance.

## P2 — malformed saved records bypass validation and break recovery

`apps/web/src/intake/pending-store.ts:42-54` accepts version-3 records after
checking top-level intent fields, attempt arrays and the state enum. It never
checks `receipt`, `problem`, `status` or the accepted receipt's nested shape and
binding. A persisted accepted record with `receipt: {}` therefore passes
`isRecord`, is returned by `list`, and reaches
`apps/web/src/intake/pending-list.tsx:109-112`. The truthy receipt enters the
render branch, then `receipt.snapshot.model` dereferences undefined and throws.
The intake view can fail instead of displaying the unreadable-record warning.
An accepted record with a missing receipt can also be labeled Stored and made
discardable without the required receipt; a mismatched receipt can be trusted
as accepted local state.

Concrete regression scenario: take an otherwise valid stored v3 accepted
record, replace its receipt with `{}`, retain its original storage key and
reload. This is malformed persisted data, not a hostile-XSS premise. The
failure follows directly from the validator and render path; this reviewer
did not execute the reproduction.

Smallest fix: validate the persisted record's nullable fields and conditional
accepted receipt structure, including snapshot fields and the receipt's
command/conversation/kind/fingerprint match to the frozen record. Invalid
records must remain untouched and appear in `unreadable`, with no send, Hide or
prune effect. Add valid-v3 malformed/missing receipt and mismatched-receipt
regressions, preserving a valid accepted-record case. Existing
`tests/intake-storage.test.mjs:85-102` only covers malformed JSON and old
versions; other tests fabricate accepted records without complete receipts,
which masks this boundary.

Two static reviewers independently confirmed this finding. No additional
actionable retry, environment-binding or multi-tab execution-safety blocker
was found in this bounded review.

## Source assessment

- Intent/body/ID are persisted and read back before POST; retries reuse them.
  Failed storage prevents sending. Unknown replies, HTTP refusals and GET 404
  remain unconfirmed; per-attempt sets are informational, not settlement proof.
- Reconnect checks saved attempted commands with GET and never automatically
  POSTs. Distinct command keys avoid overwriting a shared list. Simulated
  lost-write tests cover same-ID refusal uncertainty; this is not proof of
  atomic localStorage read/merge/write.
- Incoming receipts are checked against environment, command, conversation,
  kind and fingerprint. Rust checks expected environment inside the write
  transaction before replay or append. Queue data is environment-keyed and
  server order is retained; late work refreshes the currently selected target.
- Tokens stay in memory; persistent target fields exclude credentials. Drafts
  use tab-local sessionStorage. Fetch uses credentials:omit, redirect:error
  and cache:no-store; target validation restricts endpoints to loopback.
- Stored/queued is explicitly distinct from running/completed. No native
  dispatch is implemented or inferred.

## Evidence verification

The 44 changed browser/core source, test and example files exactly match the
checkpoint's sorted SHA-256 manifest:
`6f9780bc033bce8ae54d523a72ae2e112a9c92265b8502bd57c1a96a272ac7a1`.
All reviewed working files matched commit blobs. `source-manifest.json` and
`source-manifest.sha256` preserve the match; `snapshot/` preserves the bytes.

Independently parsed the selected native captures, whose hashes match the
prepared final-evidence record. Final direct results show:

- Node: **34 passed, zero failed/cancelled/skipped/todo**.
- Rust: **49 passed**, 14 nonempty integration binaries, zero failed/ignored/
  filtered. The direct command redirected stderr, preserving Cargo's exit;
  that run does not prove stderr was warning-free.
- tsc, oxlint, oxfmt check, Rust fmt/check, direct Vite and direct Clippy
  all-targets `-D warnings`: successful tool results. Vite reports 92 modules,
  70 ms and the disclosed third-party warnings.
- Plan checker: 30 requirements/53 scenarios/25 tickets/three adapters.
- Independent read-only Git whitespace check of `85e9028..3109aca`: exit 0.

The final retention wrapper's exit 0 is not a successful native turn: its
terminal result is `error_during_execution` after the coordinator interruption.
Individual completed check results above remain verifiable. The earlier
verify invocation completed successfully. The denied optional trimming
inspection was not repeated by this reviewer.

Coordinator-observed IAB QA is preserved in
`/tmp/zenro-m1-builder/checkpoint-browser-qa.md` and
`prompt-browser-evidence.txt`: normal/lost-reply/conflict/reload, simulated
disconnect, concurrent fixture principals, slow response, delayed target
isolation, keyboard submission and ordered final queue. The source's proxy
calls the real router before dropping the committed response, supporting the
stated failure scenario. I reviewed these observations and fixture source;
I did not rerun IAB or independently witness its earlier screenshots.

No physical mobile, physical offline, two physical devices, native execution,
SSE, reconciliation, Linux ARM64 or broad acceptance is established. Mobile
viewport override had no observable effect. Screenshots were rendered in
coordinator tool outputs; no local screenshot export is claimed. Final limited
console capture was empty, not proof of all historical logs.

## Documentation and native blocker

P3: canonical evidence is stale: 33 versus 34 Node tests, UI not_run versus
bounded observed QA, and false settlement guidance in
`state/LEARNINGS.md:99-101` and `state/DEBT.md:72`. A further explicit retry
does not settle uncertainty unless a matching receipt or proven conflict is
obtained. The coordinator may archive factual verification notes separately,
as authorized; do not silently treat stale docs as the latest result.

The evidence-only resume of native Claude session
`eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37` at 2026-10-23T21:18:50Z is a
**confirmed failed action before tools**: wrapper exit 1 / 0.791 seconds,
assistant error `authentication_failed`, "Not logged in", result
`is_error:true`, no tool calls and no permission denials. This blocks that
native writer's finalization/fix path; it is not an uncertain execution or a
successful turn despite the result subtype string `success`.

No auth change or Claude retry was attempted by this reviewer. No source or
policy edits, builds/tests, browser/provider execution or new research occurred.

Next bounded M1-04 follow-up: fix the persisted-record validator and add the
regressions above, verify the resulting exact commit, and archive this review
with the final factual QA notes. Keep native runtime/M0/Linux gates open.
