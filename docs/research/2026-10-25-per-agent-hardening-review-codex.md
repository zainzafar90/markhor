**NO-GO at `e7c6199`**, reviewed against the original `main` at `ef3e1148`. The branch improves lifecycle handling, but leaves several ways to interrupt unrelated work, misattribute output, or kill background jobs.

The original worktree was removed during the review. The linked files in the surviving checkout match the reviewed revision. Findings marked **inherited** already existed in the original `main`.

1. **P1 — OpenCode’s busy guard can interrupt the user’s terminal run.** [session-busy.rs:39](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/session-busy.rs:39), [setup.rs:45](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/setup.rs:45)  
   **Scenario:** A terminal or another client is executing the same native session. Every resumed busy session is treated as abandoned and interrupted, without proof that Zenro owns that execution. Model and permission changes also happen before the busy check.  
   **Fix:** Reject externally busy sessions before changing settings. Automatically stop only executions recorded as Zenro’s own unfinished work. T3 restricts this recovery to its `unsettled` sessions.

2. **P1 — Buffered OpenCode output can still end the next turn.** [setup.rs:38](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/setup.rs:38), [normalize.rs:83](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/normalize.rs:83)  
   **Scenario:** The SSE subscription receives an old execution’s start, text and end while setup checks and stops that execution. The new gate accepts that buffered `execution.started`, opens, and accepts the old end as the new turn’s result. The newly queued prompt can then run unseen. The new fixture omits this old start event.  
   **Fix:** After detecting a busy execution, stop it and fail this send, as T3 does, or correlate admission with the new prompt/execution identity.

3. **P1 — OpenCode can report Interrupted without sending an interrupt. Inherited; child cleanup remains unconfirmed.** [interrupt.rs:27](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/interrupt.rs:27), [turn.rs:145](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/turn.rs:145)  
   **Scenario:** Stop arrives while the prompt HTTP request is unresolved. After five seconds the driver returns `InterruptTimedOut`; that finish branch neither resolves the prompt nor interrupts it. Native work continues. Separately, pending answers delay parent cancellation, and the new child stops are detached after the parent request returns.  
   **Fix:** Resolve uncertain prompt delivery, cancel parent and children under one owned deadline, and await cleanup. Report Unknown and prevent another dispatch when cancellation cannot be confirmed.

4. **P1 — Claude’s command probe closes stdin before waiting for refresh.** [command-probe.rs:65](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/command-probe.rs:65), [command-probe.rs:87](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/command-probe.rs:87)  
   **Scenario:** `exchange()` owns the taken stdin/stdout handles. Returning an answer—or timing out—drops them before `refresh.settle()` runs. Claude receives EOF during the refresh the new guard intends to protect, risking loss of the rotated login.  
   **Fix:** Keep the pipes owned by `ask()` until refresh settlement and teardown finish; let `exchange()` borrow them.

5. **P1 — Claude plan changes during a claimed wake turn escape detection. Remaining gap.** [drive-line.rs:32](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/drive/drive-line.rs:32), [parked-agent.rs:164](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/parked-agent.rs:164)  
   **Scenario:** A wake turn is claimed before it calls `ExitPlanMode` or `EnterPlanMode`. Those later frames now pass through the active driver, where the old-turn fence drops them before `plan_switched` is updated. The user’s queued prompt can run in the changed mode and the process can be parked again.  
   **Fix:** Track native mode changes before turn filtering, across the reader handoff. Validate or restore the mode before admitting the next prompt. T3 tracks reported permission mode independently of output routing.

6. **P1 — Treating a drifted Claude process as dead kills background work and bypasses joined retirement.** [parked-agent.rs:55](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/parked-agent.rs:55), [adapter.rs:48](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/adapter.rs:48)  
   **Scenario:** A parked wake changes plan mode while background jobs remain active. `alive()` becomes false, so listing warm agents drops the process, or claiming it drops it and immediately spawns a replacement. Teardown is asynchronous and can wait for refresh, allowing overlapping processes for the same session.  
   **Fix:** Separate process liveness from reuse eligibility. Keep incompatible busy processes owned; refuse replacement until safe, and await retirement before spawning another writer.

7. **P1 — OpenCode’s idle server policy kills live background jobs.** [server-lease.rs:47](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server-lease.rs:47), [server-lease.rs:109](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server-lease.rs:109)  
   **Scenario:** The foreground turn completes while a child/background execution continues. Dropping the turn’s lease makes the server “idle”; ten minutes later its process group is killed. A binary change can trigger replacement sooner for the same reason.  
   **Fix:** Include native background activity in server ownership. T3 retains its server borrow for the open provider session, beyond individual turn futures.

8. **P1 — Codex normalizes held frames even when its filter rejects them. Inherited.** [messages.rs:133](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/messages.rs:133)  
   **Scenario:** Late notifications from an earlier turn are held until the new turn ID becomes known. The tuple expression evaluates `self.normalized(...).await` even when `ours` is false. Old text is emitted, and old completions mutate usage and steering state; only their returned outcome is ignored.  
   **Fix:** Skip rejected frames before calling `normalized()`.

9. **P1 — Pi’s reader handoff can miss a newly started background run.** [parked-pi.rs:113](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/parked-pi.rs:113), [boot.rs:19](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/boot.rs:19)  
   **Scenario:** Resume wins the select before an already queued `agent_start`, handing back `wake_open: false`. Boot checks session identity but ignores streaming/compaction state. The background run’s output then enters the new turn, and its prompt can be queued into that run. The tests wait until busy is observed, avoiding this race.  
   **Fix:** Establish an ordered state barrier using `isStreaming`, `isCompacting` and pending input. Treat pre-prompt runs as foreign and recheck identity after they settle. Zeron uses that state barrier.

10. **P1 — Claude interrupt escalation still kills during OAuth refresh. Inherited and documented.** [escalation.rs:22](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/escalation.rs:22), [group.rs:39](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/group.rs:39)  
    **Scenario:** Stop arrives during refresh and Claude does not settle promptly. Escalation sends TERM/KILL directly; the new refresh wait happens later in finish/cleanup, after the damaging signal.  
    **Fix:** Put bounded refresh settlement before interrupt escalation’s first destructive action. Route normal release and retirement through the same stop owner.

11. **P2 — Waiting for Pi’s background run still consumes the startup timeout.** [boot.rs:63](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/boot.rs:63), [watchdog.rs:20](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/watchdog.rs:20)  
    **Scenario:** A resumed Pi has an open wake run lasting over 60 seconds. `send_prompt()` leaves the phase as Booting, so the absolute handshake deadline fires despite a successful state reply and continuing wake output. Pi is killed before the user’s prompt is sent.  
    **Fix:** Give waiting for background work its own state and policy; do not treat it as an unanswered handshake.

12. **P2 — Codex’s Default-effort reset misses warm model changes. Remaining gap.** [session-open.rs:20](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-open.rs:20), [session-open.rs:69](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-open.rs:69)  
    **Scenario:** A cold resume explicitly sets model A’s default effort, then a warm turn switches to model B with Default selected. `Session::warm()` sets `EffortReset::Unneeded` and bypasses the lookup, leaving the previously persisted effort in force.  
    **Fix:** Resolve Default when the effective model changes on warm reuse, and retain enough applied state to verify the reset.

13. **P2 — Parked readers have unbounded request retention. Inherited for Claude/Codex; newly exposed in Pi.** [parked-agent.rs:161](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/parked-agent.rs:161), [codex-parked.rs:161](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-parked.rs:161), [parked-pi.rs:157](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/parked-pi.rs:157)  
    **Scenario:** Claude/Codex append whole requests without count/byte limits or removal when native requests resolve. These stale requests also keep processes busy. Pi drains dialog requests into an unbounded stdin queue, which grows if native stdin stops consuming.  
    **Fix:** Bound outstanding requests and bytes, remove cancelled/resolved requests, and apply backpressure or refuse excess requests. Zeron limits concurrent Codex requests to 32.

14. **P2 — Native stdout and stderr remain unbounded before parsing or truncation. Inherited; applies to the new parked Pi reader.** [warm-pi.rs:63](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/warm-pi.rs:63), [codex-live.rs:79](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-live.rs:79), [agent-process.rs:143](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/agent-process.rs:143), [server-diagnostics.rs:38](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server-diagnostics.rs:38)  
    **Scenario:** A huge JSON record or stderr stream without a newline grows the line buffer indefinitely. Keeping only 300 characters afterward does not bound that allocation.  
    **Fix:** Enforce byte limits while framing stdout; drain oversized stderr incrementally with bounded storage. T3’s Pi framer applies its limit before accumulating the full record.

15. **P2 — Claude/Codex stderr reader tasks can outlive stopped processes indefinitely. Inherited.** [agent-process.rs:75](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/agent-process.rs:75), [codex-live.rs:64](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-live.rs:64)  
    **Scenario:** A detached descendant retains stderr after the owned group exits. Claude’s timeout drops the join handle without aborting it; Codex never retains the handle. Repeated runs accumulate readers, descriptors and tails.  
    **Fix:** Own the drain task and abort it after bounded exit settlement. Pi’s `StderrDrain` already provides that pattern.

16. **P2 — Claude’s refresh guard can watch the wrong lock.** [refresh-lock.rs:21](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/refresh-lock.rs:21), [adapter-build.rs:16](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/adapter-build.rs:16)  
    **Scenario:** Native credential storage is relocated through `CLAUDE_SECURESTORAGE_CONFIG_DIR`, or the CLI uses the legacy config-directory lock. Zenro checks only `<config_root>/.oauth_refresh.lock` and proceeds while the actual refresh remains active.  
    **Fix:** Resolve the CLI’s credential-directory precedence and check both native lock paths. Zeron implements both in `claude/refresh_lock.rs`.

17. **P2 — Blocking metadata defeats the refresh wait’s async deadline.** [refresh-lock.rs:42](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/refresh-lock.rs:42), [refresh-lock.rs:55](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/refresh-lock.rs:55)  
    **Scenario:** The config directory sits on a stalled network or external filesystem. `std::fs::metadata()` blocks inside the async task before the deadline check; the advertised 40-second bound cannot fire. Turn completion and release can hang.  
    **Fix:** Move metadata access off the runtime worker and enforce the overall settlement deadline around the asynchronous wait.

18. **P2 — Codex forgets background activity at every park/resume boundary. Inherited.** [codex-parked.rs:106](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-parked.rs:106), [codex-parked.rs:113](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-parked.rs:113)  
    **Scenario:** A command started during the foreground turn remains active afterward. Parking creates an empty background tracker, and resumption discards that tracker again. Quiet background commands therefore appear idle and can be reaped.  
    **Fix:** Carry actual command ownership across turns and reconcile it with native background terminals. Zeron queries `thread/backgroundTerminals/list` rather than inferring activity solely from later item traffic.

19. **P2 — An idle OpenCode server still survives a Zenro crash indefinitely. Inherited and documented.** [server_start.rs:62](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server_start.rs:62), [process-record.rs:73](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-record.rs:73)  
    **Scenario:** Zenro is SIGKILLed after its last turn completes. The native server survives, while its idle timer dies with Zenro. Boot recovery loads unfinished runs and warm processes, neither of which owns this idle server.  
    **Fix:** Give the shared server a durable ownership record and include it in startup cleanup; add parent-death handling where supported.

20. **P3 — OpenCode rescans completed tool history on every streamed event. Inherited.** [dedupe.rs:84](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/dedupe.rs:84), [drive.rs:169](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/drive.rs:169)  
    **Scenario:** After N completed calls, each watchdog guard can scan all N IDs through `calls.difference(results)`. Continuing text adds work proportional to completed calls for every chunk.  
    **Fix:** Maintain an explicit set of open tool IDs and test whether it is empty.

21. **P3 — Parked Pi restarts exit polling at streamed-line frequency.** [parked-pi.rs:130](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/parked-pi.rs:130), [leader-exit.rs:8](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/leader-exit.rs:8)  
    **Scenario:** Each loop recreates `leader_exit()`, whose first poll calls `waitid()`. Incoming lines repeatedly cancel its sleep and can cause a syscall per iteration instead of preserving the intended 20 ms polling cadence.  
    **Fix:** Keep one exit-watching future alive across loop iterations.

22. **P3 — Replaced OpenCode servers leave their idle timers sleeping.** [server.rs:135](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server.rs:135), [server-lease.rs:93](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server-lease.rs:93)  
    **Scenario:** Repeated failed starts or replacements create one detached timer task each. Retired tasks retain their usage state until the next wake, up to ten minutes later.  
    **Fix:** Retain cancellation ownership for the timer and cancel it when its server is retired.

Ordinary OpenCode replacement **does drop the old stop sender**, and the reaper responds by killing the old group. I found no permanent old-server leak in that normal path.

Validation: `git diff --check` and `cargo fmt --all --check` passed. The four-adapter Cargo test command could not start because the sandbox denied `.cargo-build-lock`. Clippy, runtime tests and live CLI behavior remain unverified. No files were changed.

**Confidence: 85% in the source findings.**

