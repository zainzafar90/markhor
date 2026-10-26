NO-GO

1. **P1 — Run now retries can send twice.** [schedule-claim.rs:137](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-claim.rs:137) identifies manual runs by the server’s current second. If a run finishes but its HTTP reply is lost, retrying later creates another command, despite the UI promising safe retries. **Fix:** persist a client operation ID and reuse it across retries.

2. **P1 — Queued schedules can bypass the permission cap.** [schedule-guards.rs:69](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-guards.rs:69) checks Full Access only before enqueueing. A scheduled command waiting behind a busy or paused chat uses the chat’s newer permissions at dispatch, including Full Access. **Fix:** enforce the scheduled permission ceiling atomically when dispatch claims the command.

3. **P2 — Unknown delivery allows another unattended run.** [schedule-settle.rs:21](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-settle.rs:21) converts `DispatchUnknown` into terminal `failed`, releasing the overlap guard. After a start timeout, native work may continue; a recurring NewChat task can then send into another chat while its previous outcome remains unresolved. This also breaks ENGINEERING.md’s unknown-outcome rule. **Fix:** hold or pause the task until reconciliation establishes an outcome.

4. **P2 — Two devices can create duplicate reset resumes.** [schedule-resume.rs:141](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-resume.rs:141) accepts each device’s independent task ID. Both requests can create enabled tasks for the same limited turn and reset, and both can claim before either sends. **Fix:** enforce durable uniqueness by source run and reset time, returning the existing task.

5. **P2 — A manual send can fail to cancel a resume.** [schedule-send.rs:98](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-send.rs:98) accepts the continuation without rechecking whether the chat moved on. A manual send accepted between schedule claim and delivery therefore still gets followed by the automatic continuation. **Fix:** recheck the receipt sequence inside the acceptance transaction, before resuming the queue.

6. **P2 — “Send now” permanently blocks subsequent occurrences.** [command-status.rs:66](/Users/zainzafar/projects/fun/zenro/crates/server/src/command/command-status.rs:66) is the schedule synchronization hook, but promotion and steer delivery update command status directly. Promoting a queued scheduled message leaves its schedule row `queued`; later occurrences skip “still running.” Restart can incorrectly mark it done even if its containing turn failed. **Fix:** associate promoted scheduled messages with their containing run and settle from that run’s outcome.

7. **P2 — History pruning defeats the five-worktree cap.** [schedule-run-row.rs:130](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-run-row.rs:130) deletes the ownership rows used by the worktree guard. Five retained worktrees followed by 1,000 skipped occurrences leaves the guard counting zero, allowing more worktrees indefinitely. **Fix:** retain task-to-worktree ownership independently of prunable history.

8. **P2 — Hub peers cannot manage schedules or cancel resumes.** [schedule-api.ts:51](/Users/zainzafar/projects/fun/zenro/apps/web/src/schedule/schedule-api.ts:51) introduces `/schedule/*` requests, but the peer forwarding allowlist omits `schedule`. Resume creation forwards under `conversations`, while its cancellation fails through the hub. **Fix:** add the schedule prefix to the allowlist and test management and cancellation routes.

9. **P2 — Open run history stays stale.** [schedule-queries.ts:60](/Users/zainzafar/projects/fun/zenro/apps/web/src/schedule/schedule-queries.ts:60) has neither polling nor run-event invalidation. The task list refreshes independently, leaving an open history showing `queued` or `running` after completion. **Fix:** invalidate visible histories on relevant events and list updates.

**Verification:** 94 focused client tests passed; in-memory SQL probes reproduced retention and status defects. Rust integration, browser, and idle-wakeup gates were not run. Files unchanged. **Confidence: 95%**, based on traced execution paths and focused reproductions.

