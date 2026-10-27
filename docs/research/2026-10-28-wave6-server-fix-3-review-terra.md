NEEDS FIX

Reviewed the local branch head `d524a6d5` against `origin/main`, focusing on changes after `cc34dfd1`.

- **Move output bound — STILL OPEN** (`crates/server/src/transfer/transfer-patch-apply.rs:94`). Git returns raw filename bytes, but the check converts them lossily. On Linux, edits to three existing 100 MiB files with non-UTF-8 names bypass the size check. Preserve the path bytes and fail closed on metadata errors.
- **Move lock — STILL OPEN** (`crates/server/src/checkpoint/checkpoint-restore-steps.rs:103`, `crates/server/src/transfer/transfer-source-plan.rs:85`). A move can lock and read the manifest just after undo’s recheck, while undo still restores files and unhides turns. The target can receive restored messages without their attachments. Serialize move acquisition with undo.
- **ACP ceiling — STILL OPEN** (`crates/adapter-acp/src/acp-mode.rs:22`, `crates/adapter-acp/src/acp-turn.rs:98`). An override executable registered as `hermes` can claim `hermes-agent` and define `default` as auto-approve. Also, a live mode update during session opening is discarded. Identity and setup-time mode must be verified.
- **Continue settlement — CLOSED for the reported sequence** (`crates/server/src/handoff/handoff-start.rs:130`). Retrying Claude → Codex turn → Claude, followed by the old Claude result, leaves the new pending brief intact.
- **Staged-patch race — STILL OPEN** (`crates/server/src/transfer/transfer-target-stage.rs:73`, `:135`). Applies serialize, but a concurrent PUT can replace patch A with B while A is applying. B’s PUT and subsequent apply can both succeed although A is what landed. Serialize staging with apply.
- **Redactor stall — CLOSED** (`crates/server/src/git/git-redact.rs:36`). The reported many-token input now passes through a single output scan.
- **P2 symlink — STILL OPEN** (`crates/server/src/transfer/transfer-patch-apply.rs:94`, `:116`). A mode-less edit of a symlink with a non-UTF-8 filename bypasses the lossy path lookup; I did not establish an outside-checkout write.
- **Round 2 watermark P1 — STILL OPEN** (`crates/server/src/handoff/handoff-sessions.rs:93`). The reported intervening Codex turn is retained, but an old Claude session A can reconcile after fresh session B starts and rejects its first prompt. The update advances B’s watermark by agent key alone, so B’s next brief skips history it never saw. An in-memory SQL probe confirmed the update; fence it by native session.

**New P1 introduced by round 3:** `crates/adapter-acp/src/acp-watch.rs:27` and `crates/adapter-acp/src/acp-turn.rs:143` replay setup notifications after sending the prompt. If session open reports `dont_ask`, then queued updates report `dont_ask` followed by `default`, preflight sees the latest safe mode and sends the prompt; replay then treats the older `dont_ask` as a new drift and records the run as failed. The agent may already have acted, so retrying can duplicate work. Consume setup updates before prompting and retain an unknown outcome if a sent prompt is stopped without a confirmed result.

Confidence: 90% — based on source traces and read-only Git and SQLite probes.

🟡 Not checked: builds, live agents, or end-to-end races.

