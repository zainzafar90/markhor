# Claude `ScheduleWakeup` and the 30-minute idle reap

Built on 15 November 2026 (see "What was built" at the end). Row 1 of `docs/research/2026-11-14-t3-quirks-gap.md`.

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

## What was built (15 November 2026)

Option A, with these facts and limits.

**The signal.** No fixture holds a `ScheduleWakeup` call or result. The signal is T3's reading of the stream
(`ClaudeAdapterV2.ts:5815-5890`): the assistant `tool_use` named `ScheduleWakeup`, then the `user` frame with that
`tool_use_id`, whose top-level `tool_use_result.scheduledFor` is epoch ms (`0`: the loop was stopped; absent: the call
failed, which clears). `crates/adapter-claude/src/parked-wakeup.rs` reads exactly that, keeps one due time in `Carry`,
and clears it when a turn starts at or after due minus 120 s (T3's early-fire margin). Tests use a hand-written
fixture, `tests/fixtures/derived/schedule-wakeup.jsonl`: not a capture. If `scheduledFor` is in seconds, it reads as
long past due and pins nothing: it fails safe. The live test above is still needed to confirm the unit and that a
parked process fires the wake.

**Pin.** The adapter tells the server (`AdapterNote::Wakeup`). The server keeps the due time in memory with the chat's
background state and counts it pending until due plus 5 minutes. A parked agent with a pending wake-up is reaped at
`WAKEUP_PIN`, 2 hours from its last output, not at 30 minutes. The ceiling is 2 hours because the tool's own maximum
delay is not in any source we hold (T3 states none); if a later capture shows one, set the pin to it. Background work
keeps its own 4 h pin, which wins when both apply. Released, stopped, archived and moved chats end the process as
before. With warm chats off nothing is parked for a wake-up (the user chose to hold no idle processes), so it is lost
without a note.

**Memory.** A pending wake-up keeps one agent process alive, for up to 2 hours per chat. It counts against the warm
cap like any parked agent. At the cap the oldest agent without a pending wake-up goes first, then, if all wait, the
oldest wake-up is dropped and the chat gets a note that it was lost. No new timer and no new process: the existing
30-second reaper tick and the shared 60-second web clock are used.

**Lost note.** Any release of an agent with a pending wake-up (idle ceiling, cap, stop, archive, updater, a graceful
server shutdown or restart) writes one quiet notice block to the chat ("The agent's scheduled wake-up was lost: its
process ended before the time."). It reuses the `conversation.parked_tool` notice event, which every client and the
rebuild already read, so no contract change and no client change. A crash of the server writes no note: nothing
remembers the wake-up (in-memory by design; processes are gone after a restart anyway).

**Shown.** The chat's background list gets a last entry, id `scheduled-wakeup`, "Scheduled wake-up", while it is
pending, and the chat summary an optional `wakeup_at` (epoch ms). Web: the running-tasks line reads "2 running tasks
· Wakes in 12 min" (or only "Wakes in 12 min"), and the list shows the time under the entry. A wake-up alone does not
mark the chat as working. Fixtures: `conversation-list-wakeup.json`, `background-tasks-update-wakeup.json`.
Phone: not changed; it lists the entry as a plain running task without the time (debt).

## Live capture, 15 November 2026

One real Claude Code turn on a throwaway server confirmed the signal this note relied on.
- The agent called `ScheduleWakeup` with `{"delaySeconds": 90, "reason": …, "prompt": …, "noop": false}`.
- The result frame's top-level tool result was `{"scheduledFor": 1794703740000, "clampedDelaySeconds": 90,
  "wasClamped": false}`: `scheduledFor` is epoch milliseconds, rounded up to the next minute (119 s out for a 90 s ask).
- Markhor's chat summary showed `wakeup_at` with the same value and one "Scheduled wake-up" task while pending.
- The wake-up fired at the scheduled minute, the agent's reply reached the chat, and the pending entry cleared
  within about 8 seconds.
Not covered: a wake-up longer than the 30 minute idle limit (the reason for the pin), and the tool's maximum delay.
