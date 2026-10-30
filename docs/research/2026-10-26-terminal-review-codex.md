NO-GO

- **P1 — Host token bypasses device opt-in.** [terminal-access.rs:17](crates/server/src/terminal/terminal-access.rs:17), [access-auth.rs:77](crates/server/src/access/access-auth.rs:77): A phone using the printed host-token link can open, read and type into terminals with every device switch off. Device revocation cannot cut that master-token stream. **Fix:** Require an enabled device identity for terminal HTTP access; keep host CLI grants local.

- **P1 — Partial writes can execute twice.** [terminal-session-input.rs:71](crates/server/src/terminal/terminal-session-input.rs:71), [terminal-input-pump.ts:28](apps/web/src/terminal/terminal-input-pump.ts:28): A PTY write can deliver a prefix before its two-second timeout. The sequence remains unapplied, and the client automatically retries the entire batch, duplicating delivered commands. This breaks B4 and ENGINEERING’s unknown-outcome rule. **Fix:** Retain write progress under session ownership and prevent automatic replay of an uncertain prefix.

- **P2 — Queued input survives revocation.** [terminal-io-routes.rs:102](crates/server/src/http/terminal-io-routes.rs:102), [terminal-session-input.rs:48](crates/server/src/terminal/terminal-session-input.rs:48): Requests authorized before revocation can wait behind a blocked write, then type afterward without another permission check. **Fix:** Carry device identity into the serialized input operation, recheck before delivery, and cancel that device’s pending writes when revoked.

- **P2 — Real crashes leave job groups outside the sweep.** [process-leftovers.rs:52](crates/server/src/process/process-leftovers.rs:52): Recovery records and signals only the shell’s group. Job-control groups surviving the tty hangup are absent; Rust `Drop` does not run after SIGKILL. The crash test drops a runtime rather than killing the server process. **Fix:** Add independent session cleanup ownership covering every job group, with a real process-crash regression test.

- **P2 — Opening succeeds without durable cleanup ownership.** [terminal-registry.rs:105](crates/server/src/terminal/terminal-registry.rs:105), [terminal-registry-end.rs:39](crates/server/src/terminal/terminal-registry-end.rs:39): Open returns before the group is recorded. Marker/database failures merely log and leave the shell running, so a subsequent crash has nothing to sweep. **Fix:** Gate shell startup and successful Open on registration; kill and reap on registration failure.

- **P2 — Archive errors skip terminal shutdown.** [worktree-routes.rs:90](crates/server/src/http/worktree-routes.rs:90), [conversation-archive.rs:34](crates/server/src/conversation/conversation-archive.rs:34): Archiving commits before optional worktree removal. If removal fails, the handler returns before `end_chat`, leaving terminals running in an archived chat. **Fix:** End terminals at the committed archive transition, before fallible worktree cleanup.

- **P2 — Normal navigation exhausts input clients.** [use-terminal-screen.ts:107](apps/web/src/terminal/use-terminal-screen.ts:107), [terminal-input-log.rs:35](crates/server/src/terminal/terminal-input-log.rs:35): Each remount creates a fresh client ID; the server retains only 16 for the terminal’s lifetime. After 16 visits that type, the same device is permanently refused. **Fix:** Resume a stable per-device/per-terminal input session and sequence across remounts.

- **P2 — Close silently kills background work.** [terminal-pty.rs:90](crates/server/src/terminal/terminal-pty.rs:90): Busy checks only the foreground group. With a background job running and the shell at its prompt, Close skips confirmation and kills the job. **Fix:** Include other processes attached to the tty in the busy decision.

- **P2 — Size does not follow the last typist.** [use-terminal-screen.ts:58](apps/web/src/terminal/use-terminal-screen.ts:58): After desktop resizes a shared terminal, phone typing skips resizing because its own cached dimensions have not changed. The shell retains desktop dimensions. **Fix:** Apply the current writer’s dimensions with input, rather than relying on a local “already sent” cache.

- **P2 — Snapshots cannot restore the current screen.** [terminal-stream.rs:136](crates/server/src/terminal/terminal-stream.rs:136), [terminal-ring.rs:77](crates/server/src/terminal/terminal-ring.rs:77): Snapshots are raw byte tails, potentially missing the cursor, screen and mode sequences needed by vim/less. Reconnecting can produce an incorrect screen until redraw, violating B3. **Fix:** Maintain bounded terminal screen state and restore it on attach or overflow.

- **P2 — Required “Add to chat” is missing.** [terminal-surface.tsx:99](apps/web/src/terminal/terminal-surface.tsx:99): Selection has no action connecting it to the composer tray. B7 remains unimplemented despite being marked Must. **Fix:** Add the terminal reference action with the specified 64 KiB cap.

- **P2 — S41 gates miss required browser behavior.** [scenario-terminal.ts:24](tools/bench/src/scenario-terminal.ts:24), [bench-sizes-terminal.ts:7](tools/bench/src/bench-sizes-terminal.ts:7): Echo measures SSE arrival, not paint; flood measures no browser frames. The five-second idle window also misses the 15-second heartbeat. **Fix:** Exercise the actual renderer, measure paint/frame gaps, and observe idle beyond recurring timer intervals.

- **P3 — Idle timeout is not a setting.** [terminal-registry.rs:21](crates/server/src/terminal/terminal-registry.rs:21): Every installation must retain unattended shells for 12 hours; B5 requires a configurable limit. **Fix:** Load and validate it through `TerminalConfig`.

Confidence: **92%**, based on source tracing. `git diff --check` passed; checkout unchanged. Tests, builds, browser and tailnet checks were not run.

