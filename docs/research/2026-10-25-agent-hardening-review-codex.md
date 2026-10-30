**NO-GO for `9eaaca9`.** Reviewed `git diff 9eaaca9^1 9eaaca9` across the requested server and adapter paths. Findings are ranked below. **Remaining gap** identifies behavior that predates the merge or remains incompletely hardened.

1. **P1 — Claude’s replacement process escapes durable ownership.**  
   [turn.rs:87](crates/adapter-claude/src/turn.rs:87), [dispatch-run.rs:166](crates/server/src/dispatch/dispatch-run.rs:166). The server captures the original process group from `TurnHandle`, but lost-session recovery spawns another group inside the adapter. A server crash during the fresh turn leaves boot cleanup targeting the dead original group; the replacement can continue executing. Warm parking also retains the original identity. **Fix:** durably replace the process identity before delivering the fresh prompt.

2. **P1 — Null cleanup changes approved tool arguments.**  
   [wire-repair.rs:18](crates/contract/src/wire-repair.rs:18), [approval.rs:129](crates/adapter-claude/src/approval.rs:129). Recursive null removal traverses arbitrary tool input. Claude then echoes that altered input as `updatedInput`: approving `{"nickname":null}` executes `{}` instead. Tools where null means “clear this field” behave differently. **Fix:** preserve opaque JSON payloads; apply null defaults only to specific protocol fields during typed deserialization.

3. **P1 — OpenCode’s retry cap can report failure without stopping native work.**  
   [turn.rs:117](crates/adapter-opencode/src/turn.rs:117), [interrupt.rs:60](crates/adapter-opencode/src/interrupt.rs:60). Retry events can reach attempt eight before the prompt’s HTTP reply is processed. `Native::GaveUp` calls `interrupt_native()`, but `prompt_accepted` remains false, so cancellation is skipped. The prompt task is detached when its handle drops, while Markhor reports failure. **Fix:** resolve delivery on this path, cancel accepted or uncertain work, and retain an unknown outcome if stopping cannot be confirmed.

4. **P1 — Codex can reconcile a new run using another run’s completion. Remaining gap.**  
   [reconcile_history.rs:37](crates/adapter-codex/src/reconcile_history.rs:37). When the requested client ID is absent, text fallback accepts entries with a different `clientId`, including a previous identical prompt inside the five-second slack window. A crash before the new prompt is sent can therefore mark it completed. Untimed history also selects the latest matching prompt without proving ownership. **Fix:** exclude explicit ID mismatches; restrict legacy fallback to unambiguous evidence and return `Unknown` for untimed matches.

5. **P1 — Compaction recovery accepts evidence from before dispatch.**  
   [verdict.rs:68](crates/adapter-claude/src/verdict.rs:68), [reconcile_history.rs:102](crates/adapter-codex/src/reconcile_history.rs:102). Both compaction checks use the slack-adjusted cutoff. A compaction completed three seconds before a newly claimed `/compact` can make that unsent command recover as completed. **Fix:** never use pre-dispatch slack as affirmative execution evidence; correlate the compaction where possible and otherwise preserve uncertainty.

6. **P1 — Claude’s `image_error` can still become `Completed`. Remaining gap.**  
   [result-class.rs:15](crates/adapter-claude/src/result-class.rs:15). `image_error` is absent from `FAILED_TERMINALS`. A success envelope with `is_error=false` and that terminal reason reaches `Completed` without an `EndReason`, bypassing the server’s safeguard and allowing queue advancement. Both [T3]( /Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:3042) and [Zeron](/Users/zainzafar/explore/comet/crates/harness/src/claude/normalize.rs:85) recognize it. **Fix:** add it to failure classification and test the success-envelope case.

7. **P2 — Stderr buffering remains unbounded before tail truncation. Remaining gap.**  
   [stderr-tail.rs:94](crates/contract/src/stderr-tail.rs:94), [server-diagnostics.rs:38](crates/adapter-opencode/src/server-diagnostics.rs:38). `read_until('\n')` accumulates an unlimited line. The twelve-line/300-character limits apply afterward, and `Vec::clear()` retains the allocation. A large diagnostic or newline-free stream can exhaust server memory despite the advertised bounded tail. **Fix:** consume bounded chunks, retain bounded diagnostic text, and continue draining discarded bytes. [T3 bounds its retained stderr by chunks](/Users/zainzafar/explore/t3code/packages/provider-opencode/src/server/OpenCodeRuntime.ts:770).

8. **P2 — The version-probe deadline does not cover stdout collection.**  
   [agent-version.rs:98](crates/contract/src/agent-version.rs:98). The deadline ends when the leader exits; subsequent `read_to_string()` has neither a deadline nor a size limit. A descendant retaining stdout can block indefinitely. Waiting before draining can also make large output fill the pipe. **Fix:** collect bounded output concurrently with process waiting under one deadline, with owned cleanup for the probe process group.

9. **P2 — OpenCode can wait forever when its stream stalls during a tool.**  
   [form_drive.rs:17](crates/adapter-opencode/src/form_drive.rs:17), [sse.rs:76](crates/adapter-opencode/src/sse.rs:76). An open tool disables the watchdog, while established SSE reads have no independent liveness timeout. A wedged server or half-open connection produces neither EOF nor process exit, leaving the run working indefinitely. **Fix:** keep a transport heartbeat deadline active independently of tool silence, then reconnect and reconcile. [T3 does this separately](/Users/zainzafar/explore/t3code/packages/provider-opencode/src/server/v2/OpenCode2Client.ts:75).

10. **P2 — OpenCode’s minted prompt ID is not used for ongoing recovery. Remaining integration gap.**  
    [turn.rs:90](crates/adapter-opencode/src/turn.rs:90), [recover.rs:114](crates/adapter-opencode/src/recover.rs:114). The adapter knows the prompt ID before posting, but initializes recovery without an anchor and obtains it only from a successful HTTP reply. If that reply is lost and SSE reconnects, reconciliation has no anchor. Degraded mode then suppresses streamed deltas, potentially ending completed with missing transcript output. **Fix:** seed the driver with the minted ID before posting.

11. **P2 — Pi’s retry-storm protection is defeated by normal retry traffic. Remaining gap.**  
    [frames.rs:26](crates/adapter-pi/src/frames.rs:26), [retry.rs:40](crates/adapter-pi/src/retry.rs:40). Only `auto_retry_start` above attempt eight stops refreshing `last_output`. Interleaved `message_start`, `message_end(error)`, unknown events, or malformed lines still refresh it. Repeated unsuccessful attempts can therefore outlive the intended liveness budget. **Fix:** enforce a retry-phase deadline or retry budget independently of incidental output; test interleaved retry/error frames.

12. **P2 — Claude’s fresh-start path performs blocking work on Tokio.**  
    [turn.rs:87](crates/adapter-claude/src/turn.rs:87), [session-lost.rs:54](crates/adapter-claude/src/session-lost.rs:54). Initial startup runs through the server’s blocking pool, but recovery calls synchronous `spawn_agent()` directly from `run_turn`. That includes filesystem work and potentially the polling version probe. An uncached or failing probe blocks an executor worker and delays interrupts and other turns. **Fix:** move recovery preparation into owned blocking work or use asynchronous process probing.

13. **P2 — Stderr drain tasks can outlive their processes indefinitely. Remaining gap.**  
    [agent-process.rs:78](crates/adapter-claude/src/agent-process.rs:78), [codex-live.rs:65](crates/adapter-codex/src/codex-live.rs:65), [server_start.rs:43](crates/adapter-opencode/src/server_start.rs:43). Claude’s timed-out join detaches the task; Codex and OpenCode discard the handles immediately. An escaped descendant holding stderr open retains the task, descriptor, tail, and reader allocation across completed turns. **Fix:** own and abort drains after bounded settlement, following Pi’s [drop behavior](crates/adapter-pi/src/stderr-drain.rs:49).

14. **P2 — One non-UTF-8 stdout byte still terminates otherwise recoverable turns. Remaining gap.**  
    [agent-process.rs:141](crates/adapter-claude/src/agent-process.rs:141), [codex-live.rs:79](crates/adapter-codex/src/codex-live.rs:79), [warm-pi.rs:62](crates/adapter-pi/src/warm-pi.rs:62). All three stdout readers use UTF-8 `Lines`; a decoding error exits the driver before a subsequent valid terminal frame. Surrogate repair cannot help because JSON parsing is never reached. **Fix:** use bounded byte-based line readers with deliberate lossy decoding or malformed-line handling that preserves the stream.

15. **P2 — Pi still kills legitimate silent tools after one hour. Documented remaining gap.**  
    [watchdog.rs:11](crates/adapter-pi/src/watchdog.rs:11). An open tool multiplies the ten-minute silence limit by six instead of pausing it. A legitimate long-running shell command with no intermediate output is killed and reported failed. **Fix:** separate tool execution policy from model-output silence; retain process-exit monitoring while a tool is open.

16. **P2 — A successful Pi retry can retain the previous failure. Remaining gap versus T3.**  
    [normalize.rs:65](crates/adapter-pi/src/normalize.rs:65). After `message_end(error)`, `auto_retry_end(success=true)` leaves `stop.error` intact. If `agent_settled` follows without another successful assistant message, Markhor reports failure despite explicit recovery. [T3 clears the failure on this event](/Users/zainzafar/explore/t3code/packages/provider-pi/src/server/adapter.ts:1838). **Fix:** clear superseded retry failure on successful retry completion and cover that sequence.

17. **P2 — OpenCode does not recover a session lost between lookup and prompt. Documented remaining gap.**  
    [setup.rs:110](crates/adapter-opencode/src/setup.rs:110), [recover.rs:32](crates/adapter-opencode/src/recover.rs:32). A successful lookup followed by a typed session-not-found prompt response becomes an ordinary rejection. No fresh start or context-lost notice occurs. **Fix:** recognize confirmed session loss at prompt delivery and perform one guarded fresh start; preserve uncertainty for ambiguous transport failures.

18. **P2 — OpenCode scans completed tool history on every streamed iteration.**  
    [dedupe.rs:84](crates/adapter-opencode/src/dedupe.rs:84), [form_drive.rs:17](crates/adapter-opencode/src/form_drive.rs:17). Once all tools finish, `calls.difference(&results).next()` traverses the accumulated call set to establish emptiness. The select-loop guard repeats this for every streamed event, producing approximately `tools × streamed iterations` work. **Fix:** maintain a separate active-tool set updated on calls/results and check `is_empty()`.

19. **P2 — Codex can announce the wrong usage-limit reset.**  
    [normalize-errors.rs:90](crates/adapter-codex/src/normalize-errors.rs:90). `full_window_reset()` selects the first exhausted window. When both five-hour and weekly windows are exhausted, it can announce the earlier five-hour reset while the weekly limit still blocks requests. **Fix:** identify the applicable blocking windows and report their effective reset or show both; retain uncertainty when reset information is missing.

20. **P3 — OpenCode can publish startup failure before stderr finishes draining.**  
    [server_start.rs:106](crates/adapter-opencode/src/server_start.rs:106), [server_start.rs:145](crates/adapter-opencode/src/server_start.rs:145). Startup waits for the exit flag, which the reaper sets independently of the stderr drain. It can therefore snapshot diagnostics before the final error arrives. **Fix:** await bounded stderr settlement before publishing startup failure, then abort any unfinished drain. [T3 explicitly joins its output collectors before reporting exit](/Users/zainzafar/explore/t3code/packages/provider-opencode/src/server/OpenCodeRuntime.ts:783).

**Verification:** `cargo fmt --all --check` passed. Existing compiled binaries passed **88 focused unit tests**; their build provenance was not independently established. Six assertions against the exact v20 DDL passed in an in-memory database. A fresh Cargo test run was blocked by read-only access to `target/debug/.cargo-build-lock`. Fresh compilation, Clippy, crash integration tests, and live agents remain unverified.

I made no file changes. **Review confidence: 93%**, based on the pinned source, parent comparison, reference implementations, and limited checks above.

🟢 Read-only review complete.

