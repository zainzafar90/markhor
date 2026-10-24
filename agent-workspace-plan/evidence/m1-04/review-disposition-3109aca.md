# Sol review disposition and next Claude handoff — 3109aca

**Hold bounded browser-intake acceptance for P2 persisted-record validation.**
The supplied [Sol report](review-3109aca.md) is archived unchanged.
The coordinator records the finding as actionable; it is **not fixed, waived,
or independently reproduced at runtime** in this documentation-only follow-up.

## Reported failure

At `apps/web/src/intake/pending-store.ts:42-54`, an otherwise valid version-3
accepted record can pass the persisted validator with `receipt:{}`, a missing
receipt, or a receipt that does not match its frozen intent. At
`pending-list.tsx:109-112`, the truthy empty receipt reaches
`receipt.snapshot.model` and can throw. Missing or mismatched evidence can
also be presented as accepted/discardable local state.

Existing 34 Node / 49 Rust passes and successful normal browser QA do not cover
this boundary. The report says two static reviewers independently confirmed
it; neither that report nor this disposition claims a runtime reproduction.

The report's P3 documentation issues are corrected by this authorized
documentation-only update: final test counts, bounded observed UI QA and
refusal-retention guidance now match the captured evidence. The original
review remains unchanged as a historical record.

## Smallest authorized next implementation slice

Once the user restores native Claude's existing permitted login and continuation
is authorized with that evidence, use the same builder session
`eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`. First prove there is no existing
writer. Preserve the current sandbox, exact cache/read grants, native login/
billing route, phase branch and previous commits. No policy expansion, auth
retry, installs, provider execution, push or deployment follows from this note.

Keep the repair bounded to persisted intake validation and its meaningful
regressions:

1. Validate nullable persisted fields and conditional accepted-receipt shape,
   including nested snapshot fields and binding to the frozen command,
   conversation, kind and fingerprint. Check the existing environment binding
   consistently with the stored record format.
2. Classify invalid records as unreadable. Preserve their raw stored bytes;
   they must not be sent, hidden or pruned.
3. Add otherwise valid version-3 records with empty, malformed, missing and
   mismatched receipts, plus a valid accepted-record control. Existing malformed
   JSON/old-version cases alone are insufficient. Correct test fixtures that
   fabricate accepted state without a complete valid receipt.
4. Run the relevant approved Node/Rust and web checks after the fix, record actual
   results against the resulting source commit, and have Sol review the fix.

Do not add a new storage framework or relax the receipt/unknown-outcome rules.
If a new denial occurs, stop that action and report it; do not use alternate
tools, runtimes or paths to evade it.

## Present blocker and unaffected scope

Native Claude's final evidence-only attempt failed `authentication_failed` before
tools; [native-blocker.md](native-blocker.md) preserves exact evidence. No retry
or auth change was attempted. Parent authorized coordinator documentation and
evidence maintenance only; implementation source remains byte-identical to
`3109aca`.

Prior accepted durable intake and CORS are unaffected. Physical mobile/offline,
two physical devices, native dispatch/single ownership, SSE/reconciliation,
Linux ARM64/auth and full M0/M0-05/M1 acceptance remain unverified.

## Subsequent repair checkpoint — 2026-10-23 UTC

The historical report and disposition above are preserved. After the user
confirmed authentication restored, the same native builder session implemented
the bounded repair from `5e85bee`; authentication worked in the approved normal
macOS context with unchanged sandbox policy. The exact cause of the restricted
executor auth-status mismatch is not established.

The final module suite passes 62/62, including damaged receipt, intent and state
records kept unreadable and byte-identical without send/Hide/prune. Rust inputs
are unchanged and the captured full run passes 49/49. No browser runtime run was
performed for this repair. **Hold acceptance pending Sol re-review.**
[Repair and captured evidence](repair-intake-06.md) supersede the old practical
login blocker; all broader gates above remain open.
