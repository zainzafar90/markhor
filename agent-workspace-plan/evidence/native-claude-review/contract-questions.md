# Native review disposition for the build handoff

The four supplied redacted reports are archived unchanged, with SHA256 in
provenance.json. They describe Claude Code2.1.309 session
191ee531-3ddd-4bfd-ac07-e0ee159f74cf, one tools-disabled static review turn of
9519c976f8662afdb214dad5477cc40b8bf9652f. They do not review the newer app-server
probe. Native login success is evidence for that CLI review only, not SDK auth,
builder permissions, adapter lifecycle, resume or application acceptance. No
resume or new Claude invocation was run by this repository writer.

M0-05 questions needed for M1-01's first durable-intake slice:

1. Which commands require strict conversation revision equality? Distinct Mac/
   phone queue-next appends from one observed revision must both be accepted in
   server order (T08). Reserve mutation conflicts explicitly instead of letting
   an implementation silently reject the second append.
2. Define the immutable original receipt separately from mutable status. Define
   server-recomputed submitted-payload fingerprint and idempotency scope. Defaults
   changing after acceptance must not change the accepted model/config snapshot.
3. Concurrent identical command IDs must return one stored acceptance receipt;
   changed submitted payload must conflict. Decide durable rejection semantics.

Resolve these in the existing protocol/SQLite transaction and behavior tests
while building, without another broad plan. Observe committed rows, frozen
receipt equality and ordered acceptance; lose/delay replies at the app boundary.
This small slice sends **no native turn** and proves no external effect exactly
once. Then integrate one permitted native Claude CLI conversation with two clients
and reconnect under separately bounded coordinator assignments.

Keep later controls explicit: steer/cancel/approval delivery can be unknown;
cancel acknowledgement alone cannot release queued work. Replacement requires
process-tree evidence in addition to a DB lease or released kernel lock. Native
query/reconciliation and Linux containment remain unverified.

The report's recovered-unbound fixture counterexample requires an explicit
external second provider submission. It does not demonstrate controller automatic
resend and does not reopen accepted M0-03. FIXTURE-01 already covers the controlled
in-place-store window. The omitted test helper was inspected separately by the
coordinator, not by Claude; its EOF assertions resolve that review uncertainty
without claiming a new test run. Preserve both report and separately attributed
triage rather than silently presenting the report's proposals as accepted fixes.

No architecture change, fixture phase, automatic replay or acceptance waiver was
implemented from this report. Claude is the next primary builder, Sol the reviewer;
the coordinator selects the exact phase/m1 base and sole-writer handoff.
