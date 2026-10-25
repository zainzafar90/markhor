**NO-GO at `70dd249`.** The normal `WNOWAIT` path improves leader ownership, but cleanup can still signal unrelated groups. The reference guard has a confirmed URL-normalization bypass, and recovery still lacks reliable command correlation.

Reviewed the requested commits and their connected callers. Findings are ranked below. Process-reuse and failure-path scenarios are source-traced unless explicitly identified as executed.

1. **P1 — Cancelling an unpolled turn can reap the leader before group cleanup.** [turn.rs:20](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/turn.rs:20), [group.rs:130](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:130).

   `TurnSetup` declares `child` before `group`. If runtime shutdown cancels `run_turn(setup)` before its first poll, dropping the captured setup drops the child first. Tokio’s child destructor can reap an already-exited leader. The still-armed `ProcessGroup` then calls `killpg` without knowing the leader was reaped. A reused PGID can receive that signal.

   This follows [Rust’s field drop order](https://doc.rust-lang.org/reference/destructors.html) and [Tokio’s reaper destructor](https://github.com/tokio-rs/tokio/blob/master/tokio/src/process/unix/reap.rs), also inspected locally at the locked Tokio version.

   **Fix:** make group cleanup precede child destruction, including before-first-poll cancellation. Prefer one owner containing both resources; at minimum, correct the setup’s field order and add a cancellation regression test. This path is absent from Known gaps.

2. **P1 — Detached-group verification still has a check-to-signal reuse window.** [group.rs:101](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:101), [group.rs:110](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:110).

   `tools.ours()` produces numeric PGIDs from a snapshot. Before the subsequent `killpg`, the last original member can exit and the group ID can be reused. Cleanup then signals the replacement group. Background cleanup can execute this sequence after the turn has ended.

   **Documentation:** [PROTOCOL.md:77](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:77) explicitly admits this window. The absolute claim at [PROTOCOL.md:69](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:69)—that nothing is signalled without ownership proof—is therefore too strong.

   **Fix:** retain ownership that survives through signalling, such as pinned group leadership or kernel-backed containment. Otherwise, leave unprovable groups running. Another process listing cannot establish the requested guarantee.

3. **P1 — macOS start-time strings can identify a different process as an owned member.** [process-table.rs:61](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/process-table.rs:61), [tool-groups.rs:58](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/tool-groups.rs:58).

   Ownership uses `(PGID, PID, lstart)`. macOS `ps lstart` formats only whole seconds; [Apple’s implementation](https://github.com/apple-oss-distributions/adv_cmds/blob/main/ps/print.c) reads `p_starttime.tv_sec`. If a PID/PGID is reused within that second, a fresh listing can match the old member tuple and authorize killing the unrelated replacement.

   This is separate from the final check-to-signal window: the identity comparison itself can succeed incorrectly. Real PID reuse was not exercised.

   **Fix:** use a kernel-provided process generation identity rather than formatted start time, and preserve ownership through the signal. Known gaps does not describe this identity collision.

4. **P1 — Restart cleanup can kill a replacement group during escalation.** [process-stop.rs:24](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-stop.rs:24), [process-stop.rs:46](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-stop.rs:46).

   This is inherited server code, but pi reaches it after a Zenro crash. Ownership is checked once before SIGTERM. During the three-second grace period, polling checks only group existence. If the original group disappears and its ID is reused between polls, the replacement keeps the loop alive and receives SIGKILL.

   The old parent is gone, so the adapter’s `WNOWAIT` protection does not apply.

   **Fix:** retire ownership when its generation disappears or changes; revalidate before escalation as a minimum correction. The strict guarantee still requires ownership valid through signalling. Known gaps describes lost detached-tool records after crashes, but omits this unsafe restart escalation.

5. **P1 — Repeated slashes in file URLs bypass reference protection.** [reference-url.rs:23](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference-url.rs:23), [reference-resolve.rs:78](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference-resolve.rs:78).

   With `/refs` protected:

   ```text
   Input:             file:///refs//../a.ts
   pi / Node target:  /refs/a.ts
   Guard checks:      /a.ts
   ```

   WHATWG URL processing consumes the empty path segment when handling `..`. The Rust decoder retains the raw path, then `Path::components()` collapses repeated separators before lexical parent processing. The guard consequently allows a protected write.

   I directly confirmed the native result with installed pi 1.4.0 and Node. An existing repository path reproduced the same mismatch: pi resolved the URL to `adapter-pi/PROTOCOL.md`, while the guard’s algorithm resolved it to `crates/PROTOCOL.md`. Encoded `%2e%2e` also reproduces it.

   **Fix:** implement compatible URL processing or reject unsupported forms before allowing the write. Rejecting repeated separators in file-URL paths is a bounded conservative correction. Add literal and encoded-parent regression cases. This bypass is undocumented.

6. **P1 — Recovery can still complete the wrong command after a clock rollback.** [verdict.rs:23](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:23), [verdict.rs:51](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:51), [history.rs:33](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/history.rs:33).

   The original five-second-slack reproducer is fixed. However, a previous completed `"go"` remains affirmative evidence if its saved timestamp is at or after the new dispatch timestamp.

   For example, the clock moves backwards between turns. The previous `"go"` has timestamp `100010`; the new `"go"` dispatches at `100000` and crashes before reaching pi. The singleton previous match passes the timestamp check and its old answer becomes `Completed`.

   Timestamp filtering also skips later appended user boundaries whose timestamps precede the window, weakening the documented promise that another prompt after the match forces `Unknown`. These outcomes were confirmed through a control-flow replay of the source, not a custom Rust runtime test.

   **Fix:** persist a durable native transcript boundary or command marker before dispatch. Correlate against that boundary, and preserve later user boundaries regardless of their timestamps. Known gaps does not acknowledge this limitation.

7. **P2 — A `waitid` error can permanently disable termination and hang the turn.** [group.rs:41](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:41), [drive.rs:96](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:96), [turn.rs:133](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/turn.rs:133).

   Every non-interruption `waitid` error becomes a successful unit return after setting `reaped = true`. The driver interprets that return as an exit observation. TERM/KILL to pi are subsequently suppressed.

   If pi remains alive—for example, `waitid` is denied while the child ignores EOF or abort—interrupt escalation cannot stop it. Cleanup can then await `child.wait()` indefinitely, withholding `Ended`.

   **Fix:** return and propagate the observation error distinctly from an observed exit. Bound final waiting and provide a safe owned-child termination path, or explicitly report an unknown cleanup outcome. [PROTOCOL.md:72](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:72) documents a leak, but omits the possible permanent hang.

8. **P2 — Cleanup and scan tasks have no owner that waits for their completion.** [group.rs:83](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:83), [drive.rs:24](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:24), [turn.rs:89](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/turn.rs:89).

   Tool signals discard their task handles. Returning from `drive()` also drops an outstanding scan handle without aborting or joining it; [Tokio documents that this detaches the task](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html).

   Consequently, `Ended` can arrive while a previous detached tool remains alive and cleanup is still pending. The next turn can begin before that cleanup runs. Runtime shutdown can cancel the pending cleanup entirely, leaving a recorded tool alive.

   **Fix:** own and coalesce per-turn cleanup, await the bounded final cleanup before reporting its completion, and explicitly stop outstanding scans. The protocol mentions background execution, but does not clearly document that turn completion can precede—or abandon—the final tool kill.

9. **P2 — The Linux scan deadline does not stop the blocking scan.** [process-table.rs:18](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/process-table.rs:18), [process-table.rs:33](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/process-table.rs:33).

   Timeout drops the `spawn_blocking` handle; it does not stop `proc_table`. A stalled scan can continue while subsequent scans start, accumulating blocking workers. Runtime shutdown can then wait indefinitely for them, as [Tokio explicitly documents](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html).

   The new deadline test uses a pending async future, so it does not test worker termination, accumulation, or shutdown.

   **Fix:** retain ownership of timed-out workers, prevent overlapping replacements, and add cooperative cancellation/deadline checks. If a hard termination bound is required, use an isolatable worker. This limitation is undocumented and was not exercised on Linux.

10. **P2 — Symlink protection remains a preflight check with an undocumented mutation window.** [reference-resolve.rs:40](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference-resolve.rs:40), [reference-guard.ts:19](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/extension/reference-guard.ts:19).

    The dangling-final-link fix follows the target correctly for a stable filesystem. However, another process can replace an allowed symlink or missing parent after inspection and before pi opens the file. Native `write`/`edit` then follows the replacement into a reference.

    **Fix:** enforce the check during the actual write using verified filesystem handles or filesystem-level protection. If the extension API cannot provide that, explicitly document the mutation race and qualify the guarantee. Existing Known gaps mentions bash and extension tools, but not this native-tool race.

11. **P3 — Fractional dialog delays still differ from Node.** [dialog-timeout.rs:24](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/dialog-timeout.rs:24), [dialog-timeout.rs:83](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/dialog-timeout.rs:83).

    `1.5` produces a 1.5 ms Rust duration, and the test explicitly expects that value. Node truncates valid fractional delays to whole milliseconds. I checked both [Node’s documented behavior](https://nodejs.org/api/timers.html#settimeoutcallback-delay-args) and the installed timer implementation’s `MathTrunc`.

    Zero, negative values, and overflow handling are materially improved. This remaining discrepancy delays Zenro’s expiry by less than one millisecond.

    **Fix:** truncate valid delays before constructing the duration and correct the parity test.

12. **P3 — Two changed comments still violate the explicit comment limit.** [leader-exit.rs:7](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/leader-exit.rs:7), [turn.rs:113](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/turn.rs:113).

    Both exceed the eight-word maximum in [ENGINEERING.md:45](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:45).

    **Fix:** shorten them. The requested filename renames are implemented through explicit module paths, and no scoped adapter file exceeds 200 lines.

The original findings map as follows:

| Original finding | Round-two assessment |
|---|---|
| **1 — Unsafe cleanup** | Normal leader kill-before-reap ordering is improved and its two tests passed. Detached-group reuse remains explicitly admitted; cancellation drop ordering and other ownership holes remain. |
| **2 — Incomplete detached cleanup** | Short-lived-parent, unseen-member, failed-scan, and crash-persistence leaks are documented at [PROTOCOL.md:69](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:69). Owned-generation replacement is fixed. |
| **3 — Path normalization** | Repeated tilde slashes are corrected; drive-like URLs are conservatively denied. Repeated-slash file URLs still bypass the guard. |
| **4 — Dangling symlinks** | The original static dangling-link bypass is addressed. Concurrent filesystem mutation remains undocumented. |
| **5 — Recovery correlation** | The original slack/rewording collision is fixed. Timestamp-only correlation still permits wrong-command completion. |
| **8 — Blocking process inspection** | macOS inspection now runs outside the turn loop with timeout and `kill_on_drop`. Task ownership and Linux worker lifetime remain incomplete. |
| **9 — Dialog timeout semantics** | Zero, negative, and overflow cases are addressed. Fractional truncation remains incorrect. Infinity serialization and stale displayed dialogs are documented. |
| **13 — Repository rules** | Filename changes are implemented; two changed comments remain noncompliant. |

Verification:

- `cargo fmt --all --check` passed.
- Scoped `git diff --check` passed.
- **47 tests passed together with eight test threads**, using the existing `zenro_adapter_pi-5236a1d1a5cb28c9` executable. This includes both leader-lifetime tests.
- No process-global environment mutation was found in the reviewed pi fixtures. The executed subset shows no single-thread requirement; full-suite parallel independence remains unverified.
- Direct installed-pi/Node probes confirmed the URL mismatch. Recovery edge cases used a clearly separated source-control-flow replay.
- Fresh `cargo test --offline -p zenro-adapter-pi --no-fail-fast` was blocked by the sandbox’s build-lock write restriction. The existing executable’s live process-table test failed with sandbox `PermissionDenied`.
- Twelve tests requiring filesystem writes or process-table access were excluded from the parallel run. Fresh clippy/build, complete adapter and server crash tests, Linux execution, injected `waitid` failures, actual PID reuse, and symlink-swap execution remain unverified.

**Confidence: 95% in NO-GO**, based on the reproduced native path mismatch, passing focused checks, and traced ownership/correlation failures. No code changes were made.

🟢 Review complete; checkout unchanged.

