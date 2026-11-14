# Claude `ScheduleWakeup` and the 30-minute idle reap

Investigation only. Nothing is built. Row 1 of `docs/research/2026-11-14-t3-quirks-gap.md`.

## The question

The agent says "check back in an hour" and calls `ScheduleWakeup`. The Claude process that owns that timer is a parked
agent. The warm reaper ends an idle parked agent after 30 minutes, so the wake would never fire. Is that real?

## What is known (code)

- Reap rule: `crates/server/src/warm/warm-evict.rs` `idle_past` ends a parked agent after `IDLE_TIMEOUT` (30 min,
  `warm-policy.rs:20`), or `BUSY_PIN` (4 h) when the candidate is busy.
- Busy comes from the adapter: `Carry::busy()` in `crates/adapter-claude/src/agent-process.rs` is
  `wake_open || !roster.is_empty() || !held.is_empty()`. Roster is the last `background_tasks_changed` list.
- Nothing in `crates/adapter-claude/src` or `crates/server/src` mentions `ScheduleWakeup` outside recorded fixtures,
  and `tool_use_result` is not read anywhere. So a pending wakeup does not make a parked agent busy: it is reaped at
  30 minutes. This part is certain from the code.
- A wake that fires while the process is alive is already handled: `parked-observe.rs` sees the unprompted `init` or
  stream frames, sets `wake_open`, and the chat reads Working until its `result`.
- The only fixture mention is the `init` tool list (`tests/fixtures/t3/reset-limit.jsonl` lists `ScheduleWakeup`,
  `CronCreate`, `Monitor`): the tool exists. No fixture holds a call or a result.

## What is not known

T3 (`ClaudeAdapterV2.ts:5815-5890`) says the only sign of a pending wakeup is the tool result: the `user` frame that
carries the `ScheduleWakeup` `tool_result` has a top-level `tool_use_result.scheduledFor` (epoch ms; `0` when the
call stopped the loop). `background_tasks_changed` does not list it (T3 comment at `:5815`). Claude keeps one pending
wakeup per session; a new call replaces it. T3 also says replacing the process cancels the wakeup.

Not confirmed against a Markhor-path capture: that `scheduledFor` is present in the raw stream-json frame, its unit,
and that a wake fires in a process that was idle for the full delay (the CLI may park its timer only while the
process is alive and stdin is open).

## What a live test must show

One experiment, a real Claude Code turn on a throwaway project, run by Zain (live turns are not allowed to builders):

1. Prompt: "Call ScheduleWakeup for 5 minutes from now with prompt 'say wake'. Then stop." Capture the raw stdout of
   the turn to a file.
2. Check that the `user` frame after the tool call has `tool_use_result.scheduledFor`, and note its unit.
3. Leave the process parked (warm chats on) for 6 minutes. Check that a `system init`, then text, then `result`
   arrive on their own, and that the chat reads Working then Idle.
4. Repeat with the idle timeout temporarily lowered to 1 minute: confirm the wake is lost when the process is reaped.

## Options

**A. Do not reap while a wakeup is pending.** Read `tool_use_result.scheduledFor` from the tool result, keep it in
`Carry` (one value, replaced by a later call, cleared when its time has passed or on the stop value), and count it in
`busy()` until due plus a grace of a few minutes. The existing 4 h `BUSY_PIN` caps a bad value. Cost: one small
frame reader and a field, no timer, no table, no agent tokens. A parked process holds memory longer (about the
size of one idle Claude process) for as long as the agent asked to wait. Also shows "Scheduled wakeup" in the
running-tasks line for free if the roster line is later given a synthetic entry. Limit: a wake further than 4 h
away is lost; a server restart still loses it, as it does every parked agent.

**B. Resume the chat at the due time.** Persist `scheduledFor` per chat, and run a server timer that resumes the
session with the wake prompt when due. Cost: a durable table (migration and undo test), a timer, and a prompt the
server invents on the agent's behalf (a turn the user did not ask for, so it spends tokens and quota unseen).
Survives reaping and restarts, but the agent's own idea of the wake (its prompt, its loop state) is only as good
as what Markhor stored. Conflicts with "no new timer, no agent tokens" (`docs/specs/2026-11-14-background-tasks.md`).

## Pick

A, after the live test confirms `scheduledFor` and that a parked process fires the wake. It is the smaller change,
keeps the agent in charge of its own wake, and spends no tokens. B only if A's 4 h limit shows up in use.
