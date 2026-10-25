**NO-GO at `4eeddd2`: six findings, ranked by user impact.**

1. **[P1] OpenCode can stall the queue after a successful `/compact`.**  
   [reconcile.rs:13](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/reconcile.rs:13) only accepts a `user` message as the recovery anchor. Native OpenCode records the returned compaction ID as a [`compaction` message](https://raw.githubusercontent.com/anomalyco/opencode/v2.1.4/packages/core/src/session/message-updater.ts). If SSE drops across completion, recovery misses the terminal outcome. Zenro waits until its ten-minute watchdog expires, then fails the run and pauses subsequent messages. The [fake response:170](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/tests/fixtures/fake-opencode.py:170) incorrectly represents compaction as a user prompt, masking this mismatch.  
   **Fix:** recover compaction requests by their native ID, compaction status and following idle outcome. Cover disconnect-at-completion and restart recovery with native-shaped fixtures.

2. **[P1] Unread disappears across devices even when the transcript never loads.**  
   [use-chat-attention.ts:26](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/use-chat-attention.ts:26) derives “seen” from selection and document visibility alone. After 600 ms, opening a cold chat clears its shared unread mark even if the transcript is still loading or displays an error.  
   **Fix:** require the latest output to have loaded and been displayed before advancing the seen position.

3. **[P2] A run that becomes unknown pauses the queue without notifying the user.**  
   [run-notice.ts:14](/Users/zainzafar/projects/fun/zenro/apps/web/src/notifications/run-notice.ts:14) omits `run.dispatch_unknown`. That outcome [pauses the queue](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:158) and requires intervention, but an away user receives no desktop banner despite notifications being enabled.  
   **Fix:** notify for unknown outcomes with neutral “Needs attention” copy.

4. **[P2] A transient failure can leave a read chat permanently unread.**  
   [use-chat-attention.ts:42](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/use-chat-attention.ts:42) records the seen attempt before the request succeeds. On failure, [use-chat-marks.ts:45](/Users/zainzafar/projects/fun/zenro/apps/web/src/conversations/use-chat-marks.ts:45) refetches the unchanged server mark, but the recorded attempt suppresses another write for that output. Staying in—or reopening—the same chat does not recover it.  
   **Fix:** distinguish pending and successful attempts; clear failed attempts and retry while the chat remains visible.

5. **[P2] Snoozed chats reappear as ordinary “Elsewhere” rows.**  
   [sidebar-groups.ts:111](/Users/zainzafar/projects/fun/zenro/apps/web/src/conversations/sidebar-groups.ts:111) bypasses snooze grouping when a chat’s project is absent from the loaded project list. Pagination or filtering can therefore expose a still-snoozed chat; [sidebar-items.ts:111](/Users/zainzafar/projects/fun/zenro/apps/web/src/conversations/sidebar-items.ts:111) renders it directly.  
   **Fix:** apply the same snoozed-section handling to Elsewhere rows.

6. **[P2] OpenCode’s compaction divider can nearly double the previous context count.**  
   [context-window.rs:20](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/context-window.rs:20) treats compaction input/cache usage as `before_tokens`. Native OpenCode [aggregates usage across summary calls](https://raw.githubusercontent.com/anomalyco/opencode/v2.1.4/packages/core/src/session/compaction.ts), including a retry when the first summary misses its required format. Two calls can count the old transcript twice, producing a misleading “was X” divider. The [fixture assertion:28](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/tests/opencode/compact.rs:28) reinforces that incorrect interpretation.  
   **Fix:** emit `before_tokens: None`; the server already falls back to the last measured context.

All four adapters and their compaction fixtures were traced. Codex’s lifecycle matches its [native integration test](https://github.com/openai/codex/blob/main/codex-rs/app-server/tests/suite/v2/compaction.rs); pi matches the installed 1.4 RPC documentation. Claude’s raw boundary/post-count claims remain fixture evidence without live confirmation.

**Verification:** 27 focused web tests passed. In-memory probes reproduced both unread failures, the missing notification and the snooze case. Rust integration tests were blocked by the read-only Cargo build lock; no browser or live-agent runs were performed. No files changed.

**Review confidence: 95%**, based on reproduced cases and native-source comparisons.

🟢 Review complete: six actionable findings.

