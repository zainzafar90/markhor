# Auto-resume at limit reset

2026-11-10. Behaviour spec. Source: T3 Code `apps/server/src/orchestration-v2/UsageLimitRecoveryWorker.ts` (guards)
and `apps/server/src/scheduling/Scheduler.ts` (one due timer). Debt line: "Accounts: there is no resume at limit
reset" in `docs/debt.md`.

## What exists

The "Resume at reset" button on a usage-limit failure (`crates/server/src/schedule/schedule-resume.rs`) makes a
one-time schedule task on the chat: prompt "Continue where you left off.", due one minute after the reset,
`moved_on_seq` set to the failed turn's `run.ended` seq. The schedule loop (`schedule-loop.rs`) sleeps until
`MIN(next_due_at)` and claims each task once with a conditional update. Its guards (`schedule-guards.rs`) and its
send (`schedule-send.rs`: folder lock admission, `accept`, lifts only the "run failed" pause) already apply.

## Behaviour

1. **Opt-in per chat, off by default.** A chat mark `auto_resume` (stored in `conversations.auto_resume`, schema
   v64), changed with `MarkChange::AutoResume` and journaled as `conversation.marked`, so every device sees it and
   rebuild replays it.
2. **Arm.** When a live run ends, in the same write as `run.ended`: if the chat's flag is on and the resume offer
   rule holds (last `run.ended` is `usage_limit`, no newer receipt, a stored limit window at 95% or more resets
   after now), the server makes the same task the button makes, through the same function. Its task id is derived
   from the chat and the turn's end seq, so the same turn never arms twice. Turning the flag on while that failure
   is the chat's last turn arms it too.
3. **Fire.** The schedule loop's single next-due timer fires it. No new timer, process or poll.
4. **Restart.** The armed task is a row. On boot the loop fires due tasks once; resume tasks get the maximum
   catch-up (24 h), so a late one still resumes once, and one later than that is marked missed with a notice. The
   claim's conditional update on `next_due_at` keeps it to one send.
5. **Disarm.** Turning the flag off removes the auto-armed task if it has not fired. "Cancel" on the note removes
   any waiting resume, auto or manual. Neither re-arms by itself; turning the flag on again arms the current
   failure.
6. **Show.** The resume offer reply carries `armed` (task id and due time) whenever a waiting resume exists for
   that turn, so every device shows "Resumes at <time>" and can cancel it.

## Guards

At fire time, besides the existing guards (chat gone or archived, newer receipt, unattended full access, signed
out, a window still nearly used, daily cap):

- an agent or account switch, a move away, or a rewind after the failed turn counts as "chat moved on" (added for
  every resume task, manual too);
- the send lifts only the "run failed" pause and goes through folder admission and `accept`, so queue and steer
  rules hold.

At arm time:

- no arm when the person queued a message, steered or pressed stop after the failed turn's own message, or when
  the turn already has a resume task, waiting or fired;
- no arm without a known reset, or when the reset is already past (T3's guard: an expired window reported with a
  fresh failure cannot loop);
- **loop bound:** count the consecutive limit failures whose turn a resume task sent. At 3 the server does not arm
  again and records a run notice `auto_resume_stopped`: "Auto-resume stopped after 3 tries. Resume by hand when
  the limit resets." A message the person sends breaks the chain.
- a refusal while arming (for example too many enabled tasks) becomes the same kind of notice; it never fails the
  run's end.

## Not covered

- A run whose end is recorded by boot recovery or reconcile does not auto-arm; the button still offers a resume.
- A chat moved to another server arrives with auto-resume off; the move manifest does not carry it.
- Phone apps are unchanged. They ignore the new mark field and offer field. The mobile demo core handles the
  new mark so it still compiles.

## Budgets

- Every run end: one primary-key read of the flag. Arming only when the flag is on: a few indexed reads and one
  insert.
- Zero new timers, processes, polling or dependencies. Agent tokens: only the continuation prompt the manual
  button already sends.

## Contract (additive)

- `ConversationMarks.auto_resume: bool`, omitted when false.
- `MarkChange::AutoResume { auto_resume: bool }`.
- `ResumeOffer.armed: Option<ArmedResume { task_id, resumes_at }>`, omitted when none.
- `NoticeKind::AutoResumeStopped`.

## Tests

Fake adapter and the controllable clock (`Barriers::clock`): arm, fire, restart before due, restart after due,
each guard, the loop bound, toggle on and off, and the v64 migration.
