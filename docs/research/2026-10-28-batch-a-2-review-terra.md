NEEDS FIX

Reviewed `origin/main...origin/fix/batch-a-adapters` at head `5a617404`. References below are branch-head lines.

Previously open findings:

1. **CLOSED — Shared-server lease race.** `crates/adapter-opencode/src/server.rs:50` makes one reuse-or-retire decision; a health recovery between reads no longer retires a leased server.
2. **STILL OPEN — Steer can pass a denial.** `crates/adapter-opencode/src/approval_drive.rs:112` drains decisions, then awaits form answers. A later denial arriving during that await is missed before `steer-drive.rs:58` posts the held steer. Serialize the decisions and steer release.
3. **CLOSED — Unconfirmed stop exits.** `crates/adapter-opencode/src/turn.rs:121` and `retry-stop.rs:29` now await cancellation confirmation for lost-result and native-end exits. The child-session gaps below remain.
4. **STILL OPEN — Claude recovery output.** New steers carry interrupted text through `crates/adapter-claude/src/verdict-turn.rs:61` and `crates/server/src/run/run-reconcile-apply.rs:40`, but pre-upgrade v7 steers remain unrecognized at `steer-uuid.rs:60`. Unseen text is also capped at 64 KiB, silently omitting a larger tail.
5. **STILL OPEN — Spawn ownership window (P2).** SIGKILL between `crates/adapter-opencode/src/server_start.rs:33` and registration at `server_start.rs:51` can leave an undiscoverable server. A parent-death supervisor or durable ownership handshake is needed.

Findings first reported in the prior review:

1. **CLOSED for the reported UUID collision.** The two cited command IDs now produce different UUIDs. An in-memory translation of `crates/adapter-claude/src/steer-uuid.rs:39` produced 50,000 distinct RFC-variant version-8 UUIDs. The mapping retains only **74 command-dependent bits**, so collisions remain mathematically possible; this sample does not prove collision freedom.
2. **STILL OPEN — Refused child stop.** A busy child returning `interrupted: false` is checked, but a successful active-session response such as `{"data":null}` is treated as idle at `crates/adapter-opencode/src/session-busy.rs:19`. `interrupt.rs:102` then counts the child as stopped. Validate the listing’s shape before using absence as proof.
3. **STILL OPEN — Foreign Claude input.** With a tool pending, a foreign `[Request interrupted by user…]` entry is treated as a stop at `crates/adapter-claude/src/verdict-turn.rs:13`, rather than Unknown. Also, `steer-uuid.rs:55` accepts any UUID with the run’s 48-bit tag and version nibble, allowing a matching foreign entry to be attributed to the run. Verify against recorded steer identity.
4. **CLOSED — Unsupported-question cancellation.** `crates/adapter-opencode/src/approval_drive.rs:41` tracks the cancellation in `unsettled`; failure holds the steer.
5. **CLOSED — Lost ask confirmation (P2).** On reconnect, `crates/adapter-opencode/src/approval_recover.rs:51` removes an unsettled permission or form absent from a successful listing and releases the held steer.

**New P1 — A child created around Stop can escape cancellation.** `crates/adapter-opencode/src/interrupt.rs:49` snapshots only children already processed from the event stream. If Stop wins the select before a queued `session.created` event, that child is absent from the snapshot; parent cancellation can then be reported confirmed while the child continues. Discover and verify all children before confirming the stop, or return Unknown. This gap also existed at the previous reviewed head.

Confidence: **90%** in the source-traced findings. `git diff --check` passed and the refs remained unchanged.

🟡 No builds, tests, live-provider calls, or crash runs; the open P1s block merge.

