NEEDS FIX

Reviewed `origin/main...origin/fix/batch-a-adapters` at base `fc118faf` and PR head `a9907e68`. File and line references below refer to the PR head, not necessarily the current checkout.

**The six older P1s**

1. **CLOSED — OpenCode steer after a 5xx.** `crates/adapter-opencode/src/steer-retract.rs:32`, `:67`, `:114`  
   If OpenCode stores a steer and returns 500, the adapter now retains its inbox ID. At turn end it either confirms retraction before allowing requeue or emits `SteerUnknown`. A delivered event records the steer as delivered. This closes the original automatic-requeue path, subject to OpenCode’s DELETE semantics. The separately documented native-session fence for an *unknown* steer remains a Batch B issue.

2. **STILL OPEN — A suspect shared server can be killed with live leases.** `crates/adapter-opencode/src/server.rs:41`, `:55`, `:132`, `:149`; `crates/adapter-opencode/src/drive-quiet.rs:24`  
   A health timeout marks the server hung while conversation B holds a lease. Conversation C’s `ensure()` reads `hung = true` in `usable()`. Before its second check, B’s successful probe clears `hung`. `suspect_but_leased()` then returns false, so C drops the server and its reaper kills B’s process group. Make the reuse-or-retire decision consistent with lease ownership, even if health changes between checks.

3. **STILL OPEN — A steer can pass an unsettled denial.** `crates/adapter-opencode/src/approval_drive.rs:18`, `:58`, `:67`; `crates/adapter-opencode/src/steer-drive.rs:58`; `crates/server/src/dispatch/active-runs.rs:76`  
   A failed denial X holds steer A. Another concurrent ask Y is then denied by a later steer, placing Y’s denial in the decisions channel. If X’s delayed `permission.replied` event wins the driver’s select first, `delivered_ask()` immediately starts A’s POST without draining Y’s queued denial. Y’s denial can fail while A’s POST is in flight, and A can reach OpenCode afterward. Route every release through the queued-decision drain and keep posting blocked until those outcomes are known.

4. **STILL OPEN — OpenCode can report Interrupted without confirmed cancellation.** `crates/adapter-opencode/src/turn.rs:121`, `:130`; `crates/adapter-opencode/src/ending.rs:45`, `:67`; `crates/adapter-opencode/src/interrupt.rs:53`  
   The `InterruptTimedOut` path now waits for confirmation. But if Stop arrives while a denial is hanging and the event stream is then lost, `Outcome::NoResult` starts or leaves the interrupt task running and immediately calls `end_without_result()`. Because `facts.interrupted` is true, it reports Interrupted even if the native interrupt has not yet been sent. A native end also bypasses the new confirmation path. Use the owned cancellation result on every stop exit; report Unknown when it cannot be established.

5. **STILL OPEN — Claude recovery can still omit post-steer output.** `crates/adapter-claude/src/verdict-turn.rs:47`, `:67`; `crates/server/src/run/run-reconcile-apply.rs:27`  
   The new code recovers a completed answer after a recognized steer. But if Claude writes post-steer text alongside a `tool_use` and Markhor crashes before that text is committed, `judge_turn()` collects the text and then returns `Interrupted` without it. The server’s Interrupted reconciliation has no text to restore. Preserve recoverable partial text for interrupted turns. Also, steers from runs started before this change used random v7 UUIDs, so the new recognizer treats those old entries as foreign and returns Unknown.

6. **STILL OPEN — A reconciliation-spawned OpenCode server can escape ownership.** `crates/adapter-opencode/src/server_start.rs:33`, `:50`, `:113`; `crates/adapter-opencode/src/launch.rs:95`; `crates/server/src/notes/notes-listen.rs:59`  
   Acknowledgement now prevents use before the ownership row is committed and handles ordinary registration failures. A SIGKILL between `spawn()` and that commit still prevents both Rust cleanup and the queued note from running. On macOS the unrecorded server can survive and the next boot cannot discover it. Cover that window with a parent-death supervisor or another durable ownership mechanism.

**New findings**

1. **P1 — Distinct Claude steers can share a native UUID and the second can be falsely marked delivered.** `crates/adapter-claude/src/steer-uuid.rs:10`; `crates/adapter-claude/src/steer-ledger.rs:87`, `:109`; `crates/adapter-claude/src/drive/drive-steer.rs:14`  
   The identifier keeps only the last 32 bits of the command ID. A read-only Python probe of the branch’s byte transformation showed that valid, distinct v7 command IDs `018a0000-0002-7000-8000-0000deadbeef` and `018a0000-0003-7000-8000-0000deadbeef` produce the same native UUID for one run. If the first steer’s `started` event removes it, the second is queued, and the first steer’s later `completed` event arrives, `take_up()` matches and marks the second delivered before Claude takes it. A subsequent crash or stop can lose that command. Preserve a collision-resistant mapping for the full command ID and test this event ordering.

2. **P1 — Child interrupt refusal is counted as successful cleanup.** `crates/adapter-opencode/src/interrupt.rs:76`, `:100`; `crates/adapter-opencode/src/api.rs:158`  
   If the parent interrupt returns `true` but a child returns HTTP success with `interrupted: false`, `Ok((Ok(_), _))` counts that child as stopped. The combined result is `true`, so the adapter can report Interrupted while the child’s cancellation is unconfirmed and it may continue working. Treat `false` as unconfirmed unless an independent check proves the child is idle.

3. **P1 — Claude can attribute another user’s answer to the recovered run.** `crates/adapter-claude/src/verdict-turn.rs:12`, `:29`; `crates/adapter-claude/src/history.rs:65`  
   A real, non-meta user entry beginning `<system-reminder>` or `[Request interrupted` is treated as synthetic solely by its text. If another client enters such a prompt after Markhor’s prompt and Claude answers it, recovery can return Completed and attach that foreign answer to Markhor’s run. Distinguish native bookkeeping using reliable metadata or identity; leave an uncorrelated user entry Unknown.

4. **P1 — Unsupported questions bypass the failed-cancellation gate.** `crates/adapter-opencode/src/approval.rs:47`, `:66`; `crates/adapter-opencode/src/approval_drive.rs:28`; `crates/adapter-opencode/src/steer-drive.rs:58`  
   This is an additional inherited path. An unsupported question or form becomes `Ask::Question`; its cancellation runs detached and its result is ignored. If that cancellation fails, no pending or unsettled entry blocks a subsequent steer, so OpenCode receives the steer while still waiting on the hidden question. Track that cancellation and gate steering on its outcome.

5. **P2 — A successfully settled ask can hold steers indefinitely after its confirmation is lost.** `crates/adapter-opencode/src/approval_drive.rs:58`; `crates/adapter-opencode/src/form_drive.rs:43`; `crates/adapter-opencode/src/approval_recover.rs:19`  
   OpenCode can accept a denial or form cancellation while its HTTP response and settlement event are lost. The ID remains in `unsettled`; even a successful reconnect listing that shows the ask is absent never removes it. Steers remain held until the turn ends, potentially indefinitely during long-running native work. Reconcile unsettled IDs against a successful authoritative pending-ask listing.

Confidence: **85% in the source-traced findings**. `git diff --check` passed, the refs remained unchanged, and the checkout was clean. The UUID collision was checked with a standalone in-memory probe, not the Rust implementation.

🟡 No builds, tests, live provider calls, or crash runs were performed; the P1s need fixes before merge.

