# Background tasks: a chat that is still working says so

When an agent leaves work running after its turn (a background command, a sub-agent), the chat reads Idle today,
and when the agent wakes itself to carry on, its work shows as loose text lines. Zain's direction (14 November
2026): show it as the Claude app does. References in `docs/design-refs/`: `background-tasks-claude-mobile.jpg`
(a working mark in the header and a "2 running tasks" line) and `background-tasks-sheet-claude-mobile.png` (the
list that slides up).

## What others do

- **T3 Code** reads Claude Code's `background_tasks_changed` and `task_notification` into a "Background work"
  dialog and a banner (`ClaudeAdapterV2.ts`, `BackgroundWorkDetails.tsx`). Sub-agents hold the chat as working;
  commands are listed but do not, because they are often dev servers.
- **Zeron** makes the agent declare what it waits on through a `wait_on_background` tool, which costs agent tokens.
- We use what each agent already reports. No agent tokens, no new process, no new timer.

## What each agent reports

- **Claude Code** sends `system` / `background_tasks_changed` with the full list (`task_id`, `task_type`
  `local_bash` or `local_agent`, `description`) on every change, and an empty list when all are done. Real
  captures: `crates/adapter-claude/tests/fixtures/t3/background-after-root.jsonl`. The adapter reads it today and
  keeps only the count (`parked-observe.rs`, `Carry.background_tasks`).
- **Codex** reports command items that are still open (`commandExecution`, `status: inProgress`, with the command
  text). The adapter tracks the open item ids while parked (`parked-background.rs`) and drops the rest.
- **OpenCode** pushes nothing after a turn. Child sessions appear on its event stream (`ChildCreated`), and
  `GET /api/session/active` says which sessions are busy when asked.

## Behaviour

**The list.** Each chat has a list of background tasks: an id, a kind (command or agent) and a description.
- Claude Code: the list is the last `background_tasks_changed` snapshot.
- Codex: one entry per open command item, with its command text.
- OpenCode: one entry per child session that the last check found busy. The check rides the warm reaper's
  existing 30-second tick, and only for chats that had a child session or were busy when their turn ended. Nothing
  is asked for other chats.
- The list is empty after the agent's process exits or is released, and after a server restart.

**Working while the agent acts on its own.** From the moment a parked agent wakes itself until that burst ends
(Claude Code: a `system init` with no command, to its `result`), the chat's status is Working. No command or run
is created for it.

**In the apps.**
- A working mark in the chat header while the list is not empty, and in the chat's row in the sidebar.
- A line under the last message, "1 running task" or "N running tasks". It opens the list: a sheet from the bottom
  on a phone, a popover on desktop.
- The list has a "Running" heading and, per task, an icon for its kind, the description on one line, and the kind.
  No stop button and no "View transcript" in this version.
- The line and the mark go as soon as the list is empty. Nothing moves when they appear: the line's space is not
  reserved, but it sits below the last message, so nothing above shifts.

## The switch

A server setting, **Show background tasks**, on by default, with one choice per agent (Claude Code, Codex,
OpenCode). Off for an agent means its list is never built, and for OpenCode the 30-second check never asks.
Working-while-awake does not depend on the switch.

## Edge cases

- A dev server never ends: it stays listed and the mark stays on. The chat's status still reads Idle between
  bursts.
- The agent's process dies without a final event: the list empties when the process exit is seen.
- A chat is stopped or its agent released: the list empties.
- Several changes arrive in a burst: the last list wins.
- An unknown task kind is listed as a command.
- More than 20 tasks: the first 20 are listed and the line still shows the full count.

## Budgets

- No table, no journal event, no new timer and no agent tokens. The lists live in memory.
- OpenCode: at most one `GET /api/session/active` per 30-second tick, and none when no chat qualifies.
- A list change reaches the apps as one small summary update per chat, not per task.

## Not in this change

- Stopping a task, and opening a sub-agent's transcript from the list.
- Recording self-started work as a real turn in the journal.
- Elapsed time per task (Claude Code's snapshot has no start time).

## To confirm with a live agent

The order of `init` and `background_tasks_changed` on a wake; that every wake ends with a `result`; whether a
Codex command can outlive its turn; what OpenCode reports for a finished child.
