# Markhor M0 review @ `9519c976` (fixture code and planned contracts reviewed separately)

I worked only from the supplied packet; no tools were run. Because plan mode is active, I've written no plan file: this report is the whole deliverable. Nothing here marks T06, T14 or T19 as passed, and nothing here establishes live-provider or Linux ARM64 compatibility.

**Constraints that hold up:**
- Intent is synced before send becomes eligible.
- Any unfinished intent on reopen is synced to `unknown` before `ready`.
- A restored controller cannot `send` or `dispatch`.
- Receive and persist are separate barriers.
- Only a persisted terminal event establishes succeeded or denied.
- Corrupt state is rejected, not reset.
- The counter is a test oracle and is never read as evidence.
- An OS file lock enforces a single controller.

## 1. Current-code findings (one-intent fixture only)

**F1. Medium: a recovered controller can record `succeeded` for a native run it never bound.** (`fixtures/fake-provider/src/controller/state.rs:66-69`, `state.rs:110-115`)
- The identity check only compares `run_id` when one is already stored.
- **Timeline:** dispatch, then send. The ack is received but not persisted. The controller is killed, leaving `run_id = null` and outcome `unknown`.
  - The provider finishes run R1 (counter = 1).
  - Someone or something then submits `submit 9 plain` again (a blind resend, which the provider accepts once idle). This creates run R2 and the counter reaches 2.
  - The restarted controller accepts R2's `side_effect_result` and `completed`, binds `run_id = R2`, and persists `succeeded`.
- **Result:** the durable record claims one clean success while two native executions happened. With no persisted binding, the controller cannot tell a continuation of R1 apart from a second invocation. That is exactly the uncertainty `unknown` is meant to preserve.
- **Smallest fix:**
  - Persist a recovery marker, for example `recovered_at: Option<usize>` holding the `raw_events` length at reopen. Set it in `Store::open` at `store.rs:48-53`.
  - In `observe`, if the record was recovered with `run_id == None`, persist the events but keep the outcome `unknown`. That includes terminal events.
  - In `validate` (`state.rs:120-137`), replay to `recovered_at`, apply `Unknown`, then continue under the same rule.
- The existing `reconnected_controller_observes_the_surviving_provider_without_reinvocation` test persists the ack before the kill, so the run is bound and it is unaffected.

**F2. Low: a recovered `unknown` is overwritten in the durable file by non-terminal observations.** (`state.rs:115`, `state.rs:130-132`)
- After restart, persisting `fake.ack` or `side_effect_result` rewrites the outcome to `native_accepted` or `result_observed`.
- A crash makes it `unknown` again, but while the process is live the file has lost the fact that recovery happened.
- This weakens the README claim at `controller-fixture.md:52`.
- **Fix:** the same `recovered_at` marker; make `unknown` sticky until bound terminal evidence arrives.

**F3. Low: the creation window can permanently disable the state path.** (`store.rs:14-32`, `store.rs:52-53`)
- Two failure paths:
  - **Kill window:** if the process is killed after `create_new` but before the first `save`, it leaves a zero-byte file.
  - **Concurrent opens:** controller A creates the file, B opens the existing path and wins `try_lock`, then A fails on ownership. B then fails parsing the empty file.
- After either path, every future open rejects the file forever. This fails safe because no intent exists, but it turns "never initialized" into "corrupt."
- **Fix:** create and sync the idle state in a temporary file, then `link`/`rename` it into place. Alternatively, document that this window is outside fixture scope.

**F4. Info (test strength):** `controller-crashes.rs:67` and `:165` assert on `sent`, which is the helper's own return value.
- Freedom from resends actually rests on `no_command()` and `finish()`, and those are likely timeout-based negative checks.
- `support/controller.rs` was not supplied, so I couldn't verify them.

## 2. Planned-contract gaps (design ambiguities, not bugs in existing code)

**P1. Revision checks contradict simultaneous sends.** (PROTOCOL §1, §9 vs T08)
- **Timeline:** the Mac and the phone both submit queue-next with `expected_conversation_revision = 5`. The Mac commits, moving the revision to 6. The phone's command fails validation with a conflict. T08 expects both commands to be queued.
- **Needed:**
  - State that queue-next appends are ordered by acceptance and do not require revision equality.
  - Reserve revisions for edits, steer and reorder.
  - Say whether a rejected `command_id` is burned or can be retried with a new expected revision. If the revision is inside `payload_hash`, a retry with the same ID becomes a permanent conflict.

**P2. Receipt versus status, and what the hash covers.**
- "Return the original receipt" (§1) is ambiguous because queue position and cursor change over time. Pick one:
  - a frozen acceptance receipt plus a separate current status, or
  - only the current status.
- Define what `payload_hash` covers. It should be the submitted payload as recomputed by the server, not the resolved effective configuration. Otherwise this happens: a retry after the user changes the default model hashes differently, and the server wrongly reports a conflict for the same intent.
- Define the idempotency scope, for example a uniqueness constraint on (principal, environment, `command_id`).
- Define whether rejections are stored durably under the ID, so a retry gets the same answer.

**P3. Concurrent same-ID submissions.** T06 submits the same ID concurrently. Specify that the unique constraint in the acceptance transaction is the arbiter, and that the loser reads and returns the winner's receipt rather than returning a 409.

**P4. Steer at a turn boundary is itself a native dispatch.**
- **Timeline:** the native turn completes, but the terminal event is not yet journaled. The server still sees the run as active and forwards the steer with the expected turn ID. The provider rejects it, or an adapter turns it into a new turn.
- **Needed:** give steer its own intent/receipt record and a `dispatch_unknown` path. "Stale returns conflict" only covers staleness the server can see.

**P5. Cancel during `dispatching`.**
- **Timeline:** the runner claims the item and persists intent. The user cancels. The runner still sends the prompt, because no native turn ID exists yet to interrupt.
- **Needed:**
  - Cancel must be checked in the same transaction that writes intent.
  - After intent exists, cancel becomes `cancel_requested` against a possibly-sent turn and needs terminal evidence or an unresolved outcome.
  - A successful cancel API call must never make the next item eligible (already stated in §3; this case needs an explicit test).

**P6. Delivery of approval decisions is uncertain.**
- **Timeline:** the first decision commits atomically. The runner crashes before handing it to the provider callback. On restart the provider may still be waiting, or the request may be dead.
- **Needed:** a `decision_committed, delivery_unknown` state, separate from command `dispatch_unknown`. Specify whether a committed decision may be delivered to the same verified live request, or must expire. RECOVERY §6 says to "only issue a decision against a live request" but does not cover a decision already committed.

**P7. Releasing the lock does not prove the process tree has stopped.**
- A flock is held by the open file description. Two cases:
  - **Close-on-exec descriptor:** the lock drops when the runner dies while descendant tools keep running.
  - **Inherited descriptor:** an orphan keeps the lock and blocks legitimate recovery.
- **Needed:**
  - Require an empty-cgroup or inactive-unit check in addition to acquiring the lock (T13).
  - State which descriptors descendants inherit.
- Linux cgroup and systemd behavior here is unverified.

**P8. Effect-record evidence for queue drain.** "Continue on successful terminal completion" combined with F1's lesson means: a terminal event observed after recovery, for a run that was never bound, must not count as drain-eligible success. The contract needs this rule.

## 3. Next test packet (one only)

**Scope:** M0-03, T14 and T19 fixture scope only. Application-level T14 and T19 stay `not_run`.

**Test:** `recovered_unbound_run_never_records_success`, using the existing `Fixture`, `Controller` and scenario helpers. No provider changes are needed.

**Variant A (same run):**
1. dispatch → ack received but not persisted → kill the controller.
2. Release the effect; counter = 1.
3. Restart the controller.
4. Relay `side_effect_result` and `completed`, persisting each.

**Variant B (second run):** same as A until the R1 terminal event, which is drained and not relayed. Then the harness sends `submit 9 plain` directly to the provider and drives R2 to completion, so counter = 2. Relay R2's events to the restarted controller.

**Assertions for both variants:**
- The final state is `unknown` (not `succeeded`).
- `raw_events` holds the persisted events.
- The restarted controller emits zero commands through EOF.
- The counter oracle reads exactly 1 in A and exactly 2 in B.
- A second restart still reports `unknown`.
- The existing bound-run reconnect test still ends `succeeded`.

**Evidence:** a `regressions.md` entry with the revision, OS/architecture and limitations ("fake provider; not native; not ARM64").

**Stop condition:** stop if the fix needs more than one persisted state field plus changes to `observe`, `validate` and `Store::open`, or if it needs any provider change. In that case, record F1 as a planned M2-02/T14 requirement instead, and do not extend the fixture further.
