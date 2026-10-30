MERGE-OK

**P1 review:** No new P1s found. The dispositions below are for local PR head `2fe073ca`, compared with `origin/main` at `eba58d78`.

1. **CLOSED — Hidden later turns:** In the A → handoff → hidden C scenario, the tail query includes C and stops before it. `crates/server/src/rewind/rewind-fork-tail.rs:17`, `crates/adapter-opencode/src/fork-boundary.rs:29`.
2. **CLOSED — OpenCode race:** If B arrives between the tail check and native fork, the post-fork read rejects the result before Markhor configures or uses it. This closes the reported race without holding a lock. `crates/adapter-opencode/src/fork-boundary.rs:62`, `crates/adapter-opencode/src/setup.rs:146`.
3. **CLOSED — Message ordering:** Non-monotonic IDs now use the successor in history order. `crates/adapter-opencode/src/fork-boundary.rs:21`.
4. **CLOSED — Old unbounded forks:** An unsent boundaryless fork, including one restored by rebuild, is refused at dispatch with the requested guidance. `crates/server/src/queue/queue-claim.rs:115`, `crates/server/src/rewind/rewind-replay.rs:42`.
5. **CLOSED — Wrong account:** Forking Work’s turn after switching to Personal now resolves Work’s config directory. `crates/server/src/rewind/rewind-fork-cut.rs:62`.
6. **STILL OPEN — Missing OpenCode turn:** If B fails before its prompt arrives, then C succeeds, forking B cuts before C without verifying B exists; the displayed fork includes B but native history does not. Verify B on this path too. `crates/server/src/rewind/rewind-fork-cut.rs:123`, `crates/adapter-opencode/src/adapter.rs:107`.
7. **STILL OPEN — Long OpenCode history:** The 200-message case is paged now, but 10,000 later messages still put the pin beyond the 50-page limit. Retain or find the boundary beyond that limit. `crates/adapter-opencode/src/history_read.rs:8`.
8. **STILL OPEN — Instructions:** Updating source instructions after A still makes the fork inherit their current state. Preserve the historical state or refuse when it cannot be preserved. `crates/adapter-opencode/src/setup.rs:146`; [OpenCode fork implementation](https://raw.githubusercontent.com/anomalyco/opencode/v2.1.4/packages/core/src/session.ts).
9. **STILL OPEN — Malformed Claude record:** Truncated JSON is rejected, but a valid JSON assistant record with a numeric `uuid` is skipped, allowing A’s prompt to become the tail. Reject malformed relevant records. `crates/adapter-claude/src/tail.rs:61`.

Confidence: **90% for the scoped P1 verdict**, based on source tracing, the branch SQL exercised in memory, and small boundary models.

Not checked: builds, tests, CI, or live providers. The local tracking refs were not fetched; the checkout remained unchanged.

