# Coordinator triage of the native Claude review

This is a separately attributed local assessment, not part of Claude's unchanged report. No new implementation or test was run in this review. Snapshot: `9519c976f8662afdb214dad5477cc40b8bf9652f`.

## Highest-value contract findings

1. **Simultaneous append revision policy (M0-05/M1-01; T08):** PROTOCOL sections 1/9 include expected conversation revision validation, while T08 requires two distinct phone/Mac submissions to become ordered queue entries. If both carry the same observed revision and appends require strict equality, one conflicts. Specify which commands require compare-and-swap revision equality; do not silently make normal queue-next append equivalent to an edit. This is a planned-contract tension, not a shipped queue bug.
2. **Acceptance receipt and idempotency key (M1-01; T06/T07):** distinguish immutable original acceptance evidence from mutable current status; define the server-validated submitted-payload fingerprint, uniqueness scope and concurrent duplicate receipt behavior. A change in defaults after acceptance must not alter a retry's accepted settings or fabricate a payload conflict.
3. **Uncertain targeted control delivery (M0-05/M2-01/02):** native steer at a terminal boundary, cancellation racing dispatch, and committed approval decisions with unknown native delivery need explicit transitions. Successful cancel transport acknowledgement must not release the next queued item.
4. **Owner replacement (M1-02/M2-02):** kernel lock release is insufficient proof that provider descendants stopped. The existing plan already requires process-tree containment; descriptor inheritance and inactive-unit/empty-cgroup checks need OS test evidence, not another architecture comparison.

## Fixture findings require scope-aware disposition

- **Claude F1:** source observation is valid: when no run ID was persisted, the fixture can adopt a first later event's run ID. The reported double-effect timeline also requires an explicit external second provider invocation with the same command ID. The controller itself does not resend. Its documented one-intent/trusted relay scope omits native bindings/generations and intentionally allows deliberate provider resubmission to expose outer retry errors. Preserve the counterexample as production reconciliation proof work; do not automatically reopen accepted M0-03 or present it as an observed production duplicate-execution bug.
- **Claude F2:** later valid nonterminal stdout changes a restored unknown to an observation state, while remaining unfinished. This is useful production uncertainty-model feedback; it is not a demonstrated terminal-success or resend bug in the documented fixture. Decide whether uncertainty is an independent/sticky field when implementing actual reconciliation.
- **Claude F3:** the zero-byte creation/torn-write window is already covered by the documented controlled-barrier/in-place-store limitation FIXTURE-01. Existing corrupt state fails closed. No new storage redesign is required for the accepted fixture.
- **Claude F4:** `tests/support/controller.rs` was deliberately outside Claude's packet. A subsequent local committed-file read confirmed `finish()` drains outbound commands through EOF, and the dedicated `no_commands_through_eof()` helper exists. The helper-return `sent` assertion is not the only no-resend oracle. This resolves the report's explicit coverage uncertainty without claiming another test run.

## Next smallest queue-focused test packet

Claude proposed one unbound-recovery M0-03 counterexample test, with a strict stop condition; that proposal is preserved unchanged in `claude-review.md`. It is advisory, not authorized implementation.

For the project's main slow-link queue goal, first resolve append revision/hash/receipt rules in M0-05. Then M1-01's smallest durable-intake test packet should cover: (a) concurrent retries of one command identity with a lost client response return one immutable acceptance receipt and create one command; (b) phone/Mac distinct identities from the same observed revision are both accepted exactly once in server order; (c) a changed payload under one accepted ID conflicts, while a default-model change does not rewrite the existing accepted snapshot. Map to T06/T07/T08 and R07/R11/R12 as applicable.

Observe committed database rows, receipt equality, order/config snapshots and retry responses. Withhold responses at the test transport, rather than changing OS security/network settings. Stop after durable intake/contract evidence: no native dispatch, queue drain, owner takeover, broad UI work or automatic uncertain resend. Existing milestone dependencies remain; this review does not waive M0-02 or complete M0-05.

No source edit, auth change, billing switch, provider lifecycle probe, Linux ARM64 test or full application acceptance pass occurred. The only native model invocation was the authorized read-only review itself.
