**NO-GO for full round-two closure at `92f6870`.** The ownership and drop-order fixes are sound. Four findings remain, ranked below. Findings 1 and 2 are pre-existing risks now documented. The accepted detached-tool-process gap is excluded.

1. **P1 — Restart revalidation still cannot guarantee that the signalled group belongs to Zenro.**  
   [process-stop.rs:54](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-stop.rs:54), [process-stop.rs:72](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-stop.rs:72), [process-marker.rs:13](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-marker.rs:13).

   **Failure scenario:** The leader marker matches, then the original leader exits and is reaped before `killpg`. If the numeric group ID is reused during that interval, TERM or KILL can reach the replacement group. On macOS, whole-second `lstart` also permits an identity collision if the PID is reused within that second.

   The requested checks **are present before both signals**, and ownership changes observed during the grace period stop escalation. That fixes the original unchecked three-second escalation window. It does not preserve ownership through signalling, and the shared server path affects **every harness**.

   **Fix:** Use containment or ownership that remains valid through signalling; otherwise leave groups whose ownership cannot be established alone. Another marker read only narrows the race. [PROTOCOL.md:75](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:75) now discloses this limitation, so this is an unresolved safety boundary, not a newly introduced regression.

   This scenario is source-traced; actual PID/group reuse was not executed.

2. **P1 — Timestamp-only recovery can still complete a command that never reached pi.**  
   [verdict.rs:23](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:23), [verdict.rs:51](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:51), [run-reconcile-apply.rs:33](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-reconcile-apply.rs:33).

   **Failure scenario:** An earlier completed `"go"` was saved at `100010`. After a clock rollback, a new `"go"` dispatches at `100000`, but Zenro crashes before sending it. The old prompt passes the timestamp filter, its old answer produces `Reconciled::Completed`, and the server completes the new command using that answer.

   Filtering by timestamp can also discard a later appended user boundary after a rollback. The merge changes the disclosure, not this algorithm.

   **Fix:** Correlate against a durable native transcript boundary recorded before dispatch. Without unambiguous correlation, return `Unknown`. [PROTOCOL.md:79](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:79) accurately acknowledges the remaining problem; documentation does not prevent the wrong completion.

3. **P2 — `Cleanup::Unknown` can still be reported as completed and release the next turn.**  
   [group.rs:102](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:102), [ending.rs:21](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/ending.rs:21), [run-record.rs:135](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:135), [queue-claim.rs:26](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-claim.rs:26).

   **Failure scenario:** pi settles successfully, exit observation becomes unavailable, and final waiting times out while pi may remain alive. `TurnEnd::after(Cleanup::Unknown(...))` adds an error string but preserves `Completed`. The server clears the process record, leaves the queue active, and can start another process against the same native session.

   An interrupted result similarly remains `Interrupted` despite cleanup being unconfirmed. The uncertainty exists in the error text but has no effect on scheduling or ownership.

   **Fix:** At minimum, turn an unknown cleanup into `TurnEndStatus::Unknown`, which pauses the queue. If preserving the completed result is required, cleanup needs a separate state that holds dispatch and retains ownership until resolved. Add a regression covering cleanup timeout and the next queued command.

   This conflicts with the explicit unknown-state and timeout rules in [ENGINEERING.md:39](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:39) and [ENGINEERING.md:68](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:68).

4. **P3 — The protocol overstates which exit-watch errors appear in the final event.**  
   [PROTOCOL.md:28](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:28), [drive.rs:93](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:93), [ending.rs:69](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/ending.rs:69).

   **Failure scenario:** Exit watching fails during `Phase::Settling`. `exit_unwatchable()` calls `finish(None)`, which preserves the settled result without adding the watch error. If the subsequent reap succeeds, the delivered event can be `Completed` with `error: None`. On an interrupted turn, `end_without_result()` also discards the supplied watch-error reason.

   Therefore the claim that a failed watch ends the turn with `"cannot watch the agent's exit"` is not universally true.

   **Fix:** Qualify the protocol to describe those exceptions, or preserve the diagnostic across settlement, interruption, and cleanup. Add assertions for the final event, beyond the existing group-level error test.

The remaining round-two checks resolve as follows:

| Previous finding / requested check | Assessment at this merge |
|---|---|
| **1 — Child/drop ownership** | Fixed. `ProcessGroup` owns `Child`; its destructor signals before child-field destruction. The owner-drop regression passed. The before-first-poll integration regression exists but was not executable here. |
| **2–3 — Detached-group tracking** | Deleted, consistent with the accepted decision. Not raised as findings. |
| **4 — Restart escalation** | Marker revalidation before TERM and KILL is implemented for every harness. Residual identity/signalling risk is finding 1. |
| **5 — Repeated-slash file URLs** | Fixed. Rejection happens after control-character cleanup and before decoding. Literal and encoded-parent rejection unit tests passed. |
| **6 — Recovery correlation** | Still unresolved; now accurately disclosed. Finding 2. |
| **7 — Exit observation errors** | Distinct errors propagate, disable further group signals, and final waiting is bounded. Remaining outcome/reporting problems are findings 3–4. |
| **8–9 — Task and scan ownership** | Process scanning and detached cleanup tasks are removed. Both pipe workers belong to the turn’s `JoinSet`; dropping it aborts them. |
| **10 — Symlink mutation window** | The preflight limitation is now explicitly disclosed at [PROTOCOL.md:72](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:72), satisfying the previous documentation alternative. |
| **11 — Fractional dialog timeout** | Fixed with `trunc()`. Tests passed; installed Node timer source also truncates when inserting timers. |
| **12 — Repository rules** | Previous comment violations are fixed. No changed file exceeds 200 lines, and no scoped Rust/TypeScript block comment exceeds eight words. |

Verification performed:

- `cargo fmt --all --check` passed.
- `git diff --check 92f6870^1 92f6870` passed.
- **43 adapter unit tests passed with eight test threads**, using the existing `zenro_adapter_pi-5236a1d1a5cb28c9` executable. This includes all four process-group ownership/error tests.
- Native Node probes confirmed the repeated-slash URL interpretations; adapter rejection tests passed.
- Fresh Cargo tests and workspace clippy were blocked by the read-only `.cargo-build-lock` restriction. Ten filesystem-dependent unit tests were excluded. Server restart/crash tests were not run; `ps` execution is also denied here.
- Linux execution, actual PID reuse, live-child cleanup timeouts, and symlink-swap execution remain unverified.

No files changed. **Confidence: 93%**, based on the passing focused tests and traced server consequences; the failure scenarios above are source-derived unless explicitly identified as executed.

