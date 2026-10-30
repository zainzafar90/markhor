# Wave 5: Scheduled tasks

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
Send a saved prompt on a schedule ("every weekday at 9:00, check CI and summarise") or once later ("resume at the
limit reset"), into a chat you pick or a fresh chat each time. Runs happen on the server that owns the project, so
the phone can be off. Every run is a normal Markhor send: queued, durable, visible, never sent twice.

## Behaviours

B1 (Must). Three schedule kinds: **once** at a date and time; **at a time** on chosen weekdays; **every N** minutes
or hours, with a minimum of 15 minutes. No cron syntax.
Source: T3 has `interval {everyMs}`, `fixed_time {timeOfDay, weekdays}` and `webhook`, with no one-shot and a 60 s
minimum (`t3code/packages/contracts/src/scheduledTask.ts:25,31-56,205-209`). Zeron has no scheduler (no hits for
cron, schedule, recurring; its MCP list has no schedule tool, `comet/crates/mcp/src/tools.rs:66-230`).

B2 (Must). Each task stores its own time zone (the creating device's zone, editable). "9:00" means 9:00 there,
across DST. A time that does not exist on a spring-forward day runs at the next valid minute. A repeated hour runs
once.
Source: T3 is server-local only (`t3code/apps/server/src/scheduledTasks/ScheduledTaskService.ts:278`;
`Schedule.ts:24-37`). Markhor's hub is a VPS whose zone is not Zain's.

B3 (Must). Target: an existing chat (the prompt is queued behind any running turn, like a typed send) or a new chat
per run in a project, in the project folder or a new worktree. The agent, model and effort for new chats are stored
on the task. A run into an existing chat uses that chat's current agent and model.
Source: T3 bound vs unbound (`ScheduledTaskService.ts:812-852`); a bound run follows the thread's model (`:836-837`).

B4 (Must). A run is "done" only when its turn ends. Each run has a durable state: `pending`, `queued`, `running`,
`done`, `failed`, `skipped` (with a reason) or `missed`, plus links to the chat and run.
Source: T3 marks `succeeded` as soon as the send is accepted (`ScheduledTaskService.ts:854-859`). That hides
failed turns.

B5 (Must). Overlap: if the task's last run has not ended, the next one is `skipped: still running`. Into an
existing chat, at most one scheduled prompt per task waits in the queue.
Source: T3 skips silently with an in-memory set (`ScheduledTaskService.ts:420,724-735`).

B6 (Must). Missed runs (server down, Mac asleep): on return, a missed "at a time" or "once" run still runs if it is
less than 60 minutes late (setting per task). Otherwise it is `missed` and shown. "Every N" runs once, then
re-anchors to its grid, not to the finish time. Never more than one catch-up run per task.
Source: T3 skips fixed-time runs more than 10 min late (`t3code/apps/server/src/scheduledTasks/Schedule.ts:64-73`)
and anchors intervals on `completedAt + everyMs`, so they drift (`ScheduledTaskService.ts:866`).

B7 (Must). Agent-created tasks (through the [MCP server](2026-10-26-wave-5-agent-mcp-server.md)) are saved
**paused, waiting for your OK**. Nothing runs until a person enables it from a device. The list marks who created
each task.
Source: T3 lets an agent create live tasks; it caps their modes to the caller's (`t3code/apps/server/src/mcp/OrchestratorMcpService.ts:1786-1819`).
An agent fooled by injected text could otherwise set a recurring spend.

B8 (Must). Quota guard: a run is `skipped: limit nearly used` when the target agent's latest reported limit window
is at or over 95% (setting). A run is `skipped: signed out` when the agent last ended with signed-out.
Source: Markhor limits (`crates/contract/src/usage-limits.rs:6-13`) and end reasons (`crates/contract/src/run-end.rs:6-12`).

B9 (Must). Notify: a finished or failed scheduled run sends the normal run push/notification with the task name. A
`missed` or `skipped` run notifies once per task per day, not per run.
Source: T3 stores `lastRunError` only, with no notification (`t3code/packages/contracts/src/scheduledTask.ts:248-249`).

B10 (Must). Run now, pause, resume, edit and delete from the task list. Run now obeys B5 and B8. Deleting a task
keeps its past runs' chats.

B11 (Should). **Resume at reset.** When a turn ends with `usage_limit` and Markhor knows a reset time for that agent,
the end row offers "Resume at reset (14:20)". It makes a once task into that chat with the text "Continue where
you left off." It is cancelled if anyone sends to the chat first.
Source: T3 `t3code/apps/server/src/orchestration-v2/UsageLimitRecoveryWorker.ts:17-71` (idempotent ids `limit-resume:<thread>:<run>:<resetMs>`, `:34,56-58`),
off by default (`t3code/packages/contracts/src/settings.ts:1167-1168`). Markhor has `EndReason::UsageLimit`
(`run-end.rs:8`) and `resets_at` per window (`usage-limits.rs:12`).

B12 (Should). The chat header shows a small clock when a task targets that chat, with the next run time.

B13 (Later). Webhook triggers, run history charts, a "run only if the branch changed" condition.

## Markhor today
- No scheduler, no timer table (grep for schedule, cron, recurring in `crates/server/src` found nothing).
- The queue, the outbox and `CommandStatus` exist (`crates/contract/src/command.rs:9-154`). One run per chat
  (`one_active_run`, `crates/server/src/store/store-schema.rs:80`).
- Worktree chats exist (`ConversationMode::Worktree`, `crates/contract/src/write.rs:12-15`), plus the setup script
  on chat create (`crates/server/src/scripts/script-start.rs:138-160`).
- Push and run notices exist (`crates/server/src/push/*`, `apps/web/src/notifications/run-notice.ts`).
- The desktop shell sees Mac wake (`apps/desktop/src-tauri/src/platform/wake-observer.rs:8`); the server does not.

## Edge cases
- Mac asleep: the Mac server does not run. Tasks on Mac projects are late or missed (B6). The task editor says
  "This runs on the Mac; it won't run while the Mac sleeps" and suggests the VPS.
- Sleep and timers: a monotonic sleep can stop during macOS sleep. Due checks compare wall-clock time, and the
  timer wakes at least once a minute while any task is enabled, so a wake is noticed within 60 s.
- Clock jumps (NTP, manual change): a backward jump never repeats a run (unique run per task and due time). A forward
  jump counts as missed (B6).
- Crash after claim: the run's command id is derived from task and due time, so a restart cannot send it twice. A
  run left `pending` at boot is `failed: server restarted`, like T3 (`ScheduledTaskService.ts:966-1017`).
- Two devices edit one task: last write wins with a version check; the loser sees "changed on another device".
- Target chat archived or deleted: the run is `skipped: chat gone` and the task pauses itself.
- Worktree per run: each run adds a worktree. A task keeps at most 5 of its own; older ones are offered for the
  existing safe cleanup, never force-removed.
- Agent quirks: Codex starts read-only, so an unattended run may stop at an approval. The run stays `running` with
  "waiting for you", and B9 notifies. OpenCode and pi need their own sign-in on that host (B8).
- Large data: 1,000 runs of history per task, oldest pruned; run rows are small and link to chats.
- Phone: create and edit fit a phone sheet. The time picker uses the native input.

## Performance budget (S42)
| What | Target | How measured |
| --- | --- | --- |
| Due time to command queued | ≤ 2 s wall clock | S42: fake adapter, task due in 5 s |
| Idle wakeups, no enabled tasks | 0 | S6 trace, timer count |
| Idle wakeups, enabled tasks | ≤ 1 per minute | S42 timer count over 10 min |
| Task list with 50 tasks and 1,000 runs | server ≤ 50 ms, paint ≤ 100 ms | S42 |
| Boot recovery with 50 tasks | ≤ 20 ms added | S1 boot time unchanged |

Bench group `schedule` in `tools/bench/src/bench-groups.ts` (no browser for the server parts).

## Their bugs to avoid
- T3 reports success at dispatch, not at turn end (`ScheduledTaskService.ts:854-859`). Lesson: B4.
- T3 intervals drift by the run length (`:866`). Lesson: grid anchoring in B6.
- T3 polls every 5 s forever (`t3code/apps/server/src/scheduling/Scheduler.ts:57`). Lesson: sleep until due, 0 when
  nothing is enabled.
- T3 has no per-task zone (`ScheduledTaskService.ts:278`). Lesson: B2.

## Left out on purpose
T3's webhook relay and its queue, rate limit and dedupe (`scheduledTask.ts:75-83`; `ScheduledTaskService.ts:80-82`);
the 1,769-line settings page (`t3code/apps/web/src/components/settings/ScheduledTasksSettings.tsx`); a cron parser.
Three kinds cover the asks seen in usage.

## Hard constraints
- A scheduled run is an ordinary queued command. No side path to the agent, no auto-approval of anything.
- One unique row per (task, due time). No run is ever sent twice.
- No task runs until a person has enabled it from a paired device (B7). The MCP token cannot enable tasks.
- Max 20 enabled tasks per server, max 48 runs per task per day. Refused, not cut, past the cap.
- New DDL file for tasks and runs; numbered at merge (main is at v29). Files named `schedule-*`, each under 200 lines.

## Acceptance checklist
- [ ] Once, weekday-time and every-N tasks run at the right wall-clock time in the task's zone, across a DST change (B1, B2).
- [ ] A run into a busy chat queues behind the running turn; a second waiting prompt is skipped (B3, B5).
- [ ] A run's state reaches `done` or `failed` only when the turn ends (B4).
- [ ] A Mac asleep for 2 h gives one `missed` row, not a burst (B6).
- [ ] An MCP-created task stays paused until enabled from a device (B7).
- [ ] A 95%-used limit skips the run with the reason (B8).
- [ ] Kill -9 after claim, then boot: no second send (Edge cases).
- [ ] Resume at reset fires once, and is cancelled by a manual send (B11).

## Not verified
- That Rust's monotonic clock stops during macOS sleep for tokio timers on this Mac (assumed, so B6 uses wall time).
- Which agents report reset times reliably; Codex windows sometimes lack `resetsAt` (`t3code/apps/server/src/provider/codexUsageLimits.ts:218-232`).
- GitHub issues for T3 were not searched (no network).
