**NO-GO for deployment.** Reviewed the exact `git diff d130577^1 d130577`, connected execution and recovery paths, and local T3/Zeron sources read-only. Findings are ranked below. “Retained” identifies a pre-existing bug that still undermines the fixes being reviewed.

1. **P1 — OpenCode can execute a steer twice after HTTP 5xx — retained.**  
   [steer-retract.rs:35](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-retract.rs:35), [steer-inbox.rs:119](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-inbox.rs:119).

   **Failure:** OpenCode stores the steer but returns 500. Every non-2xx response becomes `NotTaken`, discarding native ownership. Run completion then requeues the command while its original inbox item can still execute. The opening-prompt path already recognizes this admission-before-5xx possibility.
   
   **Fix:** Treat ambiguous 5xx responses as unknown. Reconcile the deterministic native ID or confirm retraction before allowing requeue.

2. **P1 — `SteerUnknown` does not prevent reuse of the contaminated native session.**  
   [steer-retract.rs:71](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-retract.rs:71), [run-steer-unknown.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-steer-unknown.rs:29), [queue-claim.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-claim.rs:29).

   **Failure:** Retraction fails, so the steer becomes `dispatch_unknown`. This does not pause or fence the session. If the original run completes, an already queued command can automatically resume that same idle OpenCode session and wake its stranded steer. The steer can execute under the wrong run; resending it can produce another copy.
   
   **Fix:** Persist a native-session fence alongside unknown steer ownership. Prevent further dispatch until ownership is resolved, or retire the session safely.

3. **P1 — A “hung” shared server can be killed while another conversation has live work — retained.**  
   [drive-quiet.rs:24](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/drive-quiet.rs:24), [server.rs:41](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server.rs:41), [server.rs:135](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server.rs:135).

   **Failure:** Conversation A’s health request times out and sets the server-global `hung` flag. Conversation B can still hold a lease and run a long tool. Starting C makes `ensure()` drop the shared server without checking those leases; its reaper kills the whole process group, including B.
   
   **Fix:** Refuse new admissions while suspect, but coordinate retirement with every active owner. A single health timeout must not bypass active leases.

4. **P1 — Committed denials can be dropped before the steer is delivered.**  
   [command-decline.rs:35](/Users/zainzafar/projects/fun/zenro/crates/server/src/command/command-decline.rs:35), [active-runs.rs:75](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/active-runs.rs:75).

   **Failure:** SQLite marks every pending request denied/skipped, then `try_send` fans replies into bounded channels. With more than 16 pending asks, or existing backlog, replies are dropped while the separate steer channel can succeed. The native agent remains blocked on a request the UI considers resolved. Replaying the command returns `Wake::Nothing`, so it cannot repair delivery. The steer channel itself can similarly drop an earlier steer and let a later one overtake it.
   
   **Fix:** Deliver durable inputs through one ordered mechanism with backpressure outside the database writer. Gate steering on successful settlement of its preceding replies. T3’s [decline loop](/Users/zainzafar/explore/t3code/packages/client-runtime/src/state/threadRequests.ts:33) awaits success; Zeron [reserves mailbox capacity](/Users/zainzafar/explore/comet/crates/engine/src/sessions.rs:1269).

5. **P1 — OpenCode posts the steer even when native denial delivery failed.**  
   [approval_drive.rs:44](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/approval_drive.rs:44), [approval_drive.rs:79](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/approval_drive.rs:79), [form_drive.rs:28](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/form_drive.rs:28).

   **Failure:** The adapter removes the pending permission/form before answering it. A timeout or rejection is only logged; `settle_queued_asks()` then proceeds with the steer. OpenCode can remain blocked on the supposedly denied request, with no remaining local request to retry.
   
   **Fix:** Return and handle settlement outcomes. Retain unresolved native requests and hold the dependent steer until denial/skip is confirmed or explicitly unknown.

6. **P1 — Different Send-now bodies both receive success, silently losing one tab’s edit.**  
   [queue-steer.rs:66](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-steer.rs:66), [queue-steer.rs:113](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-steer.rs:113), [queued-message.tsx:30](/Users/zainzafar/projects/fun/zenro/apps/web/src/queue/queued-message.tsx:30).

   **Failure:** Tabs A and B promote the same row/run with different edited text. `already_steering()` compares only ownership, so both receive 200 while A’s text wins. B’s edit exists only in row component state; `command.promoted` unmounts that component and discards it. A mock probe reproduced both successes with only A’s text stored.
   
   **Fix:** Fingerprint the promotion body and reject differing replays. Also retain submitted edits outside the row until matching success or conflict recovery; a 409 alone cannot prevent SSE-driven unmounting.

7. **P1 — Retrying an older saved steer can delete its only remaining text.**  
   [steer-replay.ts:70](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-replay.ts:70), [use-composer-steer.ts:46](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/use-composer-steer.ts:46), [use-composer-submit.ts:121](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/use-composer-submit.ts:121).

   **Failure:** Steer A remains saved after an unknown response. The user types B and retries; A is correctly selected first. On `run_mismatch` or refusal, A’s record is deleted, but the result carries no A text. “Send as new message” queues current draft B. A is lost. An executable probe confirmed deletion.
   
   **Fix:** Carry the selected record through terminal outcomes. Keep it until explicitly resent, restored or discarded, without overwriting B.

8. **P1 — Claude recovery stops at the steer and omits its answer — retained recovery gap.**  
   [verdict.rs:112](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/verdict.rs:112), [steer-ledger.rs:44](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/steer-ledger.rs:44), [run-reconcile-pending.rs:97](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-reconcile-pending.rs:97).

   **Failure:** After a delivered steer, Claude writes further output and Zenro crashes before committing it. Reconciliation finds the opening prompt but stops at the steer’s textual user entry. It loses the post-steer answer and judges completion from the earlier segment. The native steer UUID mapping is also memory-only.
   
   **Fix:** Persist native input identities and reconcile the complete ordered input ledger, including steers. An uncorrelated later user entry should produce `Unknown`, rather than a verdict from an incomplete prefix.

9. **P1 — A reconciliation-spawned OpenCode server can escape durable ownership.**  
   [adapter.rs:148](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/adapter.rs:148), [server.rs:156](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server.rs:156), [notes-listen.rs:54](/Users/zainzafar/projects/fun/zenro/crates/server/src/notes/notes-listen.rs:54).

   **Failure:** Reconciliation can spawn `opencode serve` without creating a per-run process owner. Its shared ownership is only a fire-and-forget note. A dropped note, failed database write, or SIGKILL before commit leaves a server that the next boot cannot discover.
   
   **Fix:** Acknowledge durable ownership before exposing the process, terminate it if registration fails, and cover the spawn-to-registration crash window with parent-death cleanup.

10. **P1 — Schema v26 cannot represent overlapping replacement servers.**  
    [store-schema-shared.rs:8](/Users/zainzafar/projects/fun/zenro/crates/server/src/store/store-schema-shared.rs:8), [process-shared.rs:14](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-shared.rs:14), [server_start.rs:143](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server_start.rs:143).

    **Failure:** Replacing A schedules its asynchronous reaper, then starts B. B’s `INSERT OR REPLACE` overwrites A’s sole harness-keyed ownership row. A crash before A’s reaper kills it leaves A alive but unrecorded.
    
    **Fix:** Store ownership per process identity and remove each row only after confirmed reap. T3’s [ledger stores separate process entries](/Users/zainzafar/explore/t3code/packages/provider-opencode/src/server/OpenCodeServerLedger.ts:208).

11. **P2 — Parked replies can disappear after stdout has already been consumed.**  
    [parked-observe.rs:14](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/parked-observe.rs:14), [notes-listen.rs:37](/Users/zainzafar/projects/fun/zenro/crates/server/src/notes/notes-listen.rs:37).

    **Failure:** A final parked reply enters an in-memory channel, then its one database write fails or Zenro crashes. The consumed reply has no native message ID, acknowledgement or replay cursor, and no unfinished run owns it for boot recovery.
    
    **Fix:** Carry the native message identity, persist idempotently, and retry/recover unacknowledged output from native history or a durable spool.

12. **P2 — Resuming Claude during a wake discards the wake’s final answer.**  
    [parked-agent.rs:103](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/parked-agent.rs:103), [turn-drive.rs:40](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/turn-drive.rs:40), [drive-line.rs:45](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/drive/drive-line.rs:45).

    **Failure:** The parked reader consumes wake stream deltas but emits text only from the final assistant frame. If the next user prompt resumes the process first, the new driver’s boundary fence discards that final frame while waiting for the old wake to finish. Neither path publishes the answer.
    
    **Fix:** Transfer a wake collector across resume and publish its completed text through `conversation.parked_reply` before admitting the new prompt.

13. **P2 — Attachment disposal cancels timers without completing their waits, retaining blobs.**  
    [attachment-staging-life.ts:48](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-staging-life.ts:48), [attachment-staging.ts:63](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-staging.ts:63), [use-environment-sessions.ts:32](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/use-environment-sessions.ts:32).

    **Failure:** Disposal during upload backoff clears the callback that resolves the wait. `finish()` then refuses to settle entries, leaving `staging.wait()` and the outbox attempt pending. Unpairing also leaves the disposed session in the existing `started` set, retaining its staging state and prepared blobs. The probe remained pending after 60 simulated seconds, although all object URLs were revoked.
    
    **Fix:** Use abort-aware waits, settle entries as cancelled/lost before clearing state, and remove disposed sessions from `started`.

14. **P2 — Reload retries only one of several durable steers.**  
    [steer-record.ts:75](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-record.ts:75), [use-composer-steer.ts:124](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/use-composer-steer.ts:124).

    **Failure:** Two tabs can persist distinct in-flight IDs. Reload selects one using `.find()` and permanently marks the chat replayed. Remaining records receive no automatic retry or visible recovery and can miss their target run.
    
    **Fix:** Enumerate and drain all records in deterministic order, preserving their IDs and stopping on an unresolved outcome.

15. **P2 — Storage cleanup exceptions can wedge steering and repeatedly break SSE consumption.**  
    [steer-replay.ts:80](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-replay.ts:80), [use-composer-steer.ts:103](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/use-composer-steer.ts:103), [app-session.ts:69](/Users/zainzafar/projects/fun/zenro/apps/web/src/app/app-session.ts:69).

    **Failure:** If browser storage becomes unavailable, `removeItem()` escapes without resetting composer `busy`. In the accepted-event handler, the same exception escapes before the stream cursor advances, causing reconnect/replay failures and blocking later events.
    
    **Fix:** Make accepted-record cleanup nonthrowing, report cleanup failures separately, and reset composer activity in `finally`.

16. **P2 — Claude’s suffix helper alters recovered content and accepts ambiguous matches.**  
    [verdict-unseen.rs:6](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/verdict-unseen.rs:6).

    **Failure:** `trim()` removes meaningful indentation: history `"Hello\n    x"` with shown `"Hello\n"` recovers `"x"`. On a mismatch it appends the whole native part, potentially duplicating displayed content. It also never rejects leftover shown text after exhausting history.
    
    **Fix:** Perform exact prefix subtraction, preserve suffix bytes, and return `Unknown` on mismatch or unconsumed shown text.

17. **P2 — Codex and Pi still append already displayed recovery text — retained.**  
    [reconcile_history.rs:83](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/reconcile_history.rs:83), [verdict.rs:88](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:88), [run-reconcile-apply.rs:52](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-reconcile-apply.rs:52).

    **Failure:** Both adapters ignore `shown_text` and return their recovered answer. After a crash with partial output already committed, the server adds that answer again.
    
    **Fix:** Apply the strict shown-prefix recovery contract to every adapter returning recovered text.

18. **P2 — Missed promoted steers fall back in original queue order, not steering order.**  
    [run-steer.rs:119](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-steer.rs:119).

    **Failure:** Queue A is accepted, composer steer B follows, then A is promoted. If both miss delivery, `waiting_steers()` sorts by immutable receipt sequence and executes A before B. The actual steering order was B then A. An in-memory execution of the source SQL confirmed the reversal.
    
    **Fix:** Persist each steer/promotion’s acceptance sequence and use it for settlement order. Zeron maintains separate [FIFO pending and accepted steer ledgers](/Users/zainzafar/explore/comet/crates/harness/src/codex/mod.rs:1656).

19. **P2 — OpenCode answer requests stop the driver from processing Stop, shutdown and output.**  
    [drive.rs:152](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/drive.rs:152), [approval_drive.rs:56](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/approval_drive.rs:56), [form_drive.rs:40](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/form_drive.rs:40).

    **Failure:** A stalled answer request is awaited inside a selected branch. Until it completes or times out, the driver does not poll SSE, Stop, process exit, shutdown or watchdogs. Multiple replies serialize these delays.
    
    **Fix:** Poll owned answer futures alongside lifecycle signals. Gate the dependent steer on settlement without stopping the rest of the driver. These are async waits, not synchronous Tokio-thread blocking.

20. **P2 — Notes backpressure blocks Claude process ownership and cleanup.**  
    [parked-agent.rs:112](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/parked-agent.rs:112), [warm-reaper.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-reaper.rs:29).

    **Failure:** The parked process owner awaits `notes.send()` inside its select branch. When the shared 64-item channel fills behind slow persistence, it stops polling resume and child exit. Release waits on that task, and sequential warm reaping can stall behind it.
    
    **Fix:** Keep pending notes transferable and make forwarding cancellation-aware. Resume and teardown need independent progress and a bounded forced-cleanup path.

21. **P2 — Boot recovery materializes all shown transcripts and launches all checks concurrently.**  
    [run-reconcile-pending.rs:110](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-reconcile-pending.rs:110), [run-reconcile.rs:28](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-reconcile.rs:28), [transcript.rs:118](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/transcript.rs:118).

    **Failure:** The new query retains every unfinished run’s complete assistant text before reconciliation starts. `join_all` then starts all checks, each Claude check potentially reading another 50 MiB plus parsed allocations. Large simultaneous recoveries can exhaust memory before settling.
    
    **Fix:** Load requests incrementally, bound concurrency and transcript bytes, and return explicit unknown outcomes when recovery exceeds its budget.

22. **P2 — Bounded input channels still feed unbounded adapter buffers — retained.**  
    [steer-inbox.rs:37](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-inbox.rs:37), [codex-steer.rs:23](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-steer.rs:23), [steer-queue.rs:16](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/steer-queue.rs:16).

    **Failure:** Drivers drain bounded mailboxes into unrestricted pending text queues and delivery ledgers. A long-running turn with a stalled native consumer can accumulate large text payloads despite the channel limit; the request rate limit does not bound outstanding bytes.
    
    **Fix:** Bound outstanding count and bytes throughout delivery. Keep excess accepted work durably in SQLite rather than draining it into memory.

23. **P3 — OpenCode retains every historical directory and repeatedly probes all of them.**  
    [server-lease.rs:90](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server-lease.rs:90), [server-idle.rs:120](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server-idle.rs:120).

    **Failure:** A long-lived server accumulates worktree paths without removal. Each activity check clones that set and performs sequential requests, each allowing ten seconds. Cleanup work grows with historical directories rather than current work.
    
    **Fix:** Retain directories only while they own sessions or background obligations, or use a supported global activity query.

The atomic promotion transaction closes the former create-steer/cancel-original gap. Boot recovery also converts unresolved steers to unknown before reconciliation, preventing the previously alleged automatic Claude requeue. OpenCode reconnect recovery now recognizes known steer boundaries. I found no surviving object-URL leak in the tested removal/disposal paths; finding 13 concerns unresolved waits and retained blobs.

**Verification:** 48 focused web tests passed, and `git diff --check d130577^1 d130577` passed. Read-only probes reproduced saved-text deletion, single-record selection, conflicting promotion success, attachment-disposal hangs and fallback-order reversal. No Rust build/integration suite, browser benchmark or live agent prompt was run. I made no changes.

**Confidence: 92%.** The findings follow inspected paths and focused probes; native timing and process-crash scenarios still need regression tests.

🟢 Review complete; deployment remains NO-GO.

