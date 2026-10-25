**NO-GO on `6fe7ca0`.** The main risks are stale output completing the wrong turn and processes escaping both the warm cap and crash cleanup.

Reviewed against the merge’s first parent, with local T3 `e9d61252` and Zeron `4443e6b` as reference implementations. Findings are ranked below.

1. **P1 — Claude can complete a new command using an older background wake result.**  
   [turn.rs:55](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/turn.rs:55), [normalize.rs:172](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/normalize.rs:172)

   Parking stops stdout consumption. If a background task produces a wake turn while parked, its output remains buffered. The next send queues its prompt, creates a fresh normalizer, and reads those older frames. The first successful `result` completes the new Zenro run, potentially before its prompt has been processed. Output and usage land on the wrong command, and the queue can advance prematurely.

   **Fix:** retain a process-scoped reader and correlate submitted prompts with native command lifecycles before accepting their terminal result. Zeron does this with prompt UUIDs, lifecycle confirmations, and boundary-result handling in [claude/mod.rs:1264](/Users/zainzafar/explore/comet/crates/harness/src/claude/mod.rs:1264).

2. **P1 — Codex accepts stale notifications from previous turns of the same thread.**  
   [messages.rs:94](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/messages.rs:94), [normalize.rs:55](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/normalize.rs:55), [usage.rs:23](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/usage.rs:23)

   Filtering checks `threadId`, but never the current `turnId`. Buffered background item events therefore enter the next run. An older terminal notification can end it; an older usage update can establish the wrong baseline. For example, an old `total=1000,last=100` followed by the new turn’s `total=1040,last=40` reports **140 tokens instead of 40**. The server preserves that supplied run count.

   **Fix:** route notifications by native turn ID, buffering events until the new turn’s identity is established. Keep usage baselines with the process/thread. T3 routes both background output and usage by native turn identity: [CodexAdapterV2.ts:4272](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:4272), [4382](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:4382).

3. **P1 — A rejected warm-turn start leaves an untracked parked process.**  
   [dispatch-run.rs:109](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/dispatch-run.rs:109), [warm-chats.rs:60](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-chats.rs:60)

   `before_turn` removes the server entry before the adapter claims its process. If validation then rejects the request—for example, its working directory was deleted—the adapter still holds the parked process. The error branch nevertheless calls `started`, deleting its durable warm row. The process is now outside the cap, reaper, and boot ledger.

   **Fix:** retain ownership until claim succeeds. On a synchronous rejection, explicitly release the adapter slot before forgetting its row, or restore the original parked entry.

4. **P1 — Persistence failures can remove the last durable process owner.**  
   [dispatch-run.rs:117](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/dispatch-run.rs:117), [warm-chats.rs:120](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-chats.rs:120)

   During reuse, `remember_process` only logs a failed write, after which `started` deletes the previous warm record. During parking, a failed `record_warm`—or missing process identity—still allows parking and successful completion. [record_end:135](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:135) then clears the active process record. A crash in either gap leaves no cleanup identity.

   **Fix:** make ownership transfer conditional on confirmed persistence. Atomically move durable ownership between active and parked states; if parking cannot be recorded, terminate the process rather than retaining it.

5. **P2 — Claude keeps its parked process when the completion receiver has disappeared.**  
   [turn.rs:75](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/turn.rs:75)

   If the receiver closes after the final usage event was accepted but before `Parked` is sent, Claude parks the process and merely logs the failed send. The server may already have attempted cleanup before that parking occurred. No server entry is subsequently created, so the child and pipe tasks can remain indefinitely.

   **Fix:** release that exact parked instance when the parking notification fails. Codex already handles this at [turn.rs:96](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/turn.rs:96); pi handles failed completion delivery at [warm-pi.rs:82](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/warm-pi.rs:82).

6. **P2 — Boot cleanup erases warm records even when cleanup failed.**  
   [process-leftovers.rs:43](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-leftovers.rs:43), [process-leftovers.rs:79](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-leftovers.rs:79)

   A failed identity probe or signal is logged and converted to `false`; boot then deletes **every** warm row and continues. A surviving parked process permanently loses its cleanup record.

   The inherited leader-only check also treats a missing leader as a gone group, although descendants can survive: [process-stop.rs:48](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-stop.rs:48).

   **Fix:** preserve failed cleanup records and distinguish confirmed cleanup from unknown outcomes. Add parent-death containment for same-group descendants. T3’s EOF watchdog addresses server crashes directly: [ClaudeAdapterV2.ts:316](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:316). Do not blindly signal a recycled group ID.

7. **P2 — Server shutdown does not explicitly stop parked agents.**  
   [server-running.rs:17](/Users/zainzafar/projects/fun/zenro/crates/server/src/server-running.rs:17), [server-start.rs:144](/Users/zainzafar/projects/fun/zenro/crates/server/src/server-start.rs:144)

   Shutdown interrupts active runs and stops server tasks, but never drains warm agents. Cleanup depends on the last adapter `Arc` being dropped. A caller retaining an adapter—supported by the public API and used by the tests—keeps its parked processes alive after `shutdown()` returns. The reaper has already stopped.

   **Fix:** stop new parking, explicitly drain this server’s parked agents, and await the reaper before releasing ownership. T3 explicitly releases all sessions during shutdown: [ProviderSessionManager.ts:2016](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:2016).

8. **P2 — Eviction treats running background work as idle and skips graceful teardown.**  
   [warm-policy.rs:75](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-policy.rs:75), [warm-chats.rs:164](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-chats.rs:164)

   Idleness is measured solely from foreground completion. Background progress cannot refresh it because parked stdout is unread. Timeout, cap eviction, or a settings replacement can therefore kill ongoing work. Release drops the process immediately, bypassing the adapters’ graceful stop paths; detached tool groups remain a cleanup gap.

   **Fix:** track background activity continuously and give it a bounded pin. For forced eviction, explicitly cancel and settle work, then perform graceful teardown with escalation. T3 checks background work before idle release and replacement: [ProviderSessionManager.ts:1084](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:1084), [ClaudeAdapterV2.ts:9303](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:9303). Zeron additionally snapshots and terminates descendants during graceful shutdown: [owned.rs:58](/Users/zainzafar/explore/comet/crates/harness/src/process/owned.rs:58).

9. **P2 — Reaping and eviction can act on a newer parked generation.**  
   [warm-reaper.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-reaper.rs:29), [warm-chats.rs:154](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-chats.rs:154), [warm-store.rs:55](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-store.rs:55)

   Candidate lists contain only conversation IDs. Suppose expired entries A and B are collected. While releasing A awaits storage, B serves another turn and parks again. The subsequent `release(B)` kills B’s fresh process. Deletion by conversation ID alone also permits an older cleanup operation to erase a replacement’s durable row.

   **Fix:** carry a parked-generation/process token through candidate selection, adapter release, and conditional SQL deletion. Recheck it atomically when removing the entry. T3 guards idle release with both generation and runtime identity: [ProviderSessionManager.ts:1075](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:1075).

10. **P2 — Concurrent Settings writes can leave live policy different from persisted policy.**  
    [warm-chats.rs:144](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-chats.rs:144)

    Database commit and in-memory assignment are separate. An “on” request can commit and pause; an “off” request can commit, update memory, and return; the first request can then overwrite memory with “on”. The database says off while agents continue parking until restart.

    **Fix:** serialize the whole policy update, or update the cache in commit order using the store’s `after_commit` mechanism. Test concurrent clients and consistency after reopening the database.

11. **P2 — Archiving during a turn allows that chat to become warm afterward.**  
    [worktree-routes.rs:79](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/worktree-routes.rs:79), [warm-chats.rs:101](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-chats.rs:101)

    Archiving intentionally permits an active run to continue. Its one-time warm release finds no parked entry. When the run finishes, `settle` parks it without checking archival state. The archived chat consumes a slot and can evict a useful chat.

    **Fix:** coordinate archival eligibility with parking so either ordering ends with no parked agent. Add an archive-during-run test; the existing archive test covers an already parked chat.

12. **P2 — The supported Claude warm path without `init` never emits `SessionStarted`.**  
    [turn.rs:57](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/turn.rs:57), [drive.rs:38](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/drive.rs:38), [normalize.rs:107](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/normalize.rs:107)

    The driver explicitly accommodates warm turns without another `init`, but its fresh normalizer only emits `SessionStarted` from `init`. Such a run remains `dispatching` while producing output, omits `run.started`, and loses retained model context. The fake warm test replays `init` every turn, masking this.

    **Fix:** retain confirmed session/model metadata with the process and emit the per-run start event on reuse, with duplicate-init suppression. Codex already implements that pattern in [session-open.rs:32](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-open.rs:32).

13. **P3 — Model and effort changes unnecessarily discard reusable processes.**  
    [warm-policy.rs:16](/Users/zainzafar/projects/fun/zenro/crates/server/src/warm/warm-policy.rs:16)

    The fingerprint forces a cold process for every model or effort change, adding startup and resume work. This is conservative behavior, but misses a major benefit of persistent processes.

    **Fix:** separate launch-only settings from settings each adapter can apply live, retaining cold fallback for unsupported resets. T3 applies supported Claude changes live at [ClaudeAdapterV2.ts:9254](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:9254). Zeron explicitly distinguishes Codex reconfiguration from replacement, including resets that require replacement: [codex/mod.rs:646](/Users/zainzafar/explore/comet/crates/harness/src/codex/mod.rs:646).

14. **P3 — Restart cleanup scales serially with the warm-process count.**  
    [process-leftovers.rs:36](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-leftovers.rs:36), [process-stop.rs:6](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-stop.rs:6)

    Cleanup runs sequentially before the listener starts. Each TERM-resistant process can consume three seconds, so five add roughly fifteen seconds; unlimited warming removes the count bound.

    **Fix:** deduplicate process identities and clean them with bounded concurrency, preserving identity checks and recording unresolved cleanup individually.

The ordinary path preserves buffered readers and resets turn-local normalization/accounting state. I found no independent map-growth leak there. The ownership failures above are what let retained processes, pipes, and tasks escape the cap. Neither reference implementation has Zenro’s warm-count cap; that addition is useful once ownership is reliable.

**Verification:** 36 selected unit checks passed using existing binaries. A fresh `cargo test --offline --locked -p zenro-contract warm::` was blocked by read-only access to `.cargo-build-lock`. Builds, full suites, browser flows, live native turns, and new race/crash reproductions were not run. The committed benchmark uses the fake harness and measures only the Zenro PID, so it does not establish total native warm-agent memory usage. No files were changed.

🟢 Review complete. NO-GO on warm chats; confidence in these findings: 94%.

