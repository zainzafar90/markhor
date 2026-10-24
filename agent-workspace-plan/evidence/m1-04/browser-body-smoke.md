# Focused browser recovery smoke — 8a552c9

Observed on 2026-10-24 UTC in the in-app browser against committed source
`8a552c9d1541d27dbd2de72678371ba6e4fc9298`, after the native builder stopped.
The app loaded its final Vite bundle `index-DZDl-XrB.js` (dist file hashes in
[invocation.json](browser-body-smoke/invocation.json)). A temporary Python
stdlib server served the unchanged built app and a test-only storage page;
no Vite/Rust rebuild, implementation edit, install or policy change occurred.
The existing compiled fixture ran the real intake router and fresh SQLite
store, with no provider runner or dispatch.

## Isolation and method

The initial receipt/state pass on `60e9875` verified the target namespace
`http://localhost:7411|conv-browser` empty before seeding. This final pass
resumed only those 14 owned synthetic records, requiring every exact known
hash before writing. It preserved 13 damaged records and a valid actual receipt,
then added two unconfirmed bodies with model/policy settings and one valid
pending control. Other targets were never enumerated or changed; the previous
selected-target preference was restored. Tokens are the public fixture test
principal and remained tab-memory only.

Fixture environment: `env-browser-fixture-1792800196-54838`.
UIorigin `http://127.0.0.1:4173`; APIalias `http://localhost:7411` points to
that loopback fixture. The helper is UI tooling under `/tmp`, not app code.
Browser evaluator calls were read-only; test storage writes used explicit
helper buttons. [Helper source](browser-body-smoke/helper.html) and
[server source](browser-body-smoke/server.py) are archived.

## Observed final-code results

| Case | Result |
|---|---|
| Malformed accepted receipts | Empty, missing/null receipt, missing snapshot, non-string model all appear only in unreadable warning after reload; app renders without a crash. |
| Mismatched receipts / states | Command, conversation, kind and fingerprint mismatches, plus unknown/missing state, remain unreadable without accepted rows or controls. |
| Executable body extras | `qa-r07-model` adds `settings.model`; `qa-r07-policy` adds `settings.permission_policy_ref`. Both appear only as unreadable on initial load, reload and connection. No Send/Retry/Hide button or accepted label exists for either. |
| Exact raw preservation | All 15 protected strings match byte-for-byte in all 3 exported snapshots, with matching SHA256s. No damaged record is deleted or rewritten. |
| Connect | Identifies the new environment; fixture request log contains zero POSTs before explicit Send. Invalid bodies cause no automatic request. |
| Valid pending | `qa-r07-validpending` renders Saved here before connection, then exposes Send. Explicit Send returns actual HTTP201 at position1; receipt/model render normally and survive reload. Token clears on reload. |
| Server effects | Exactly one POST observed: `qa-r07-validpending`, delivered HTTP201/#1, receipt SHA256 `ea3cbb51034711bf4cba89a4a369a6bfcaf52e16cdf52741fd23688fa08e6657`. Neither corrupt body ID appears as a POST. |
| Valid Hide | Hide removes only that valid newly accepted control. Final storage contains 16 records: 15 unreadable plus the earlier valid actual receipt. Protected bytes still15/15 unchanged. |
| Console | Captured warn/error log, limit100, returned `[]` before cleanup. |

The same selected target also renders the earlier actual receipt from a prior
fixture environment; that row is a local history control, not proof this new
server holds it. The initial synthetic accepted render control was explicitly
labelled synthetic and later damaged; it was never treated as server acceptance
evidence in this report. Receipt means stored/queued, never running/completed.

## Earlier UI cases and limits

[The preceding checkpoint](browser-receipt-checkpoint/checkpoint-60e9875.md)
observed13 receipt/state damage cases after cross-tab corruption; storage events
removed the stale accepted Hide row and unsent Send row. The supported UI cannot
force a click before React refreshes those rows. Atomic stale-save/send refusal
and zero-submit proofs therefore remain the64-test module evidence, not a claimed
browser race reproduction. The earlier pass did not exercise body settings and
did not close Sol's added-settings P2.

Screenshots were rendered in this coordinator conversation at 1280x720. No
supported local screenshot export was available; no screenshot file is claimed.
The app, DOM and raw-storage evidence are observed desktop results only. Mobile,
physical offline/two devices, native ownership/dispatch, SSE/reconciliation,
Linux and full M0/M1 gates remain unverified. **Pending Sol final re-review;
no browser-slice acceptance is claimed.**

## Cleanup / provenance

Only coordinator-started servers were stopped with Ctrl-C. Both fixtures exited 0;
test ports 4173/7410/7411/7412 had no listeners afterward. Final test tabs 8/9/10
closed; prior selected target restored; exact synthetic raw records and fixture
databases retained. An initial attempt before server startup produced a connection
error. Binding its internal `data:` error page was blocked by browser URL policy;
that read stopped, with no policy change or retry of the denied URL. The allowed
localhost helper later opened directly in a fresh tab.

[Provenance and artifact hashes](browser-smoke-provenance.json),
[verified results](browser-body-smoke/verified-results.json), and
[raw snapshot1](browser-body-smoke/snapshot-0001.json),
[snapshot2](browser-body-smoke/snapshot-0002.json),
[snapshot3](browser-body-smoke/snapshot-0003.json) distinguish exact captured
synthetic storage from these transcribed UI observations. Implementation/test
hashes remain identical to the committed64-Node/49-Rust checkpoint.
