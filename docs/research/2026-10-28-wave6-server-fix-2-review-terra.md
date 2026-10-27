NEEDS FIX

Reviewed branch head `cc34dfd1`. File and line references below are from that head.

- **Move execution — CLOSED for the reported filter attack.** `crates/server/src/transfer/transfer-patch-apply.rs:17` applies with an isolated Git directory and configuration; `transfer-target-worktree.rs:63` disables checkout hooks. I did not establish a direct outside-checkout write or patch-triggered execution.
- **Move output bound — STILL OPEN.** `transfer-patch-check.rs:73` counts binary literals only. Small text patches against three existing 100 MiB files pass while Git materializes over 200 MiB. Bound the resulting files as well.
- **Move lock — STILL OPEN.** `checkpoint-restore-steps.rs:67` checks before acquiring the folder lock. An undo can pass that check, pause, then modify files and unhide turns after the move snapshot. Reconciliation itself is fenced at `run-reconcile-apply.rs:27`.
- **Missing Claude history — CLOSED.** `adapter-claude/src/transcript.rs:45` returns unknown when `run.started` exists and the history file is missing.
- **ACP ceiling — STILL OPEN.** `adapter-acp/src/acp-mode.rs:24` trusts any executable named `hermes`. Also, `acp-model.rs:47` discards a mode-change notification during setup; the stale session mode can then permit the prompt. Mid-prompt drift is handled. Verify agent identity and retain setup-time mode updates.
- **Explicit permission choice — CLOSED for the reported sequence.** `handoff-chosen.rs:38` records Ask followed by Auto-accept edits; `handoff-pending.rs:35` carries that ceiling to the next pick.
- **Continue settlement and late reconciliation — STILL OPEN.** `handoff-start.rs:99` matches agent and session, but not the pending switch. An old Claude run can reconcile after Claude → Codex, a completed Codex turn, and a switch back to the same Claude session; it clears the new pending brief.
- **URL credential — CLOSED for the reported values.** `share-redact-embedded.rs:111` hides `token=*visible123` and percent-encoded parameter names.
- **Staged-patch race — STILL OPEN as a serialization gap.** `transfer-target-stage.rs:123` seals each read, so replacing bytes after validation no longer substitutes an unchecked patch. But two overlapping applies can seal different valid patches before the state changes; both write, and `:138` ignores the second failed transition. Serialize apply and staging.
- **Redactor stall — STILL OPEN.** `share-redact.rs:25` reaches `git-redact.rs:48`, which repeatedly shifts the remaining string. An in-memory model of `x,` followed by 160,000 `ghp_,` tokens moved about 64 GB for an 800 KB input. Use a single output pass.
- **P2 symlink — STILL OPEN.** `transfer-patch-check.rs:44` rejects the reported rename, but a mode-less edit of an existing symlink passes. A read-only `git apply --check` accepted that edit; a child write through the link was rejected. [Git’s apply code](https://github.com/git/git/blob/v2.50.1/apply.c#L3560-L3582) derives missing modes from the existing file.

**New P1 introduced by round 2:** `handoff-sessions.rs:93` advances the old agent’s watermark to the ordinal of its late recovered answer. If Codex completed a turn in between, switching back to Claude skips that Codex turn in the brief. An in-memory SQL probe reproduced the skipped ordinal. Track what the dispatched session actually saw.

Confidence: 90% — the blockers follow from branch-head traces and read-only probes.

Not checked: builds, Rust tests, live agents, actual outside-checkout writes, or end-to-end race execution.

