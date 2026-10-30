# UX ideas from real usage

2026-10-25. Product ideas drawn from 60 days of one heavy user's agent sessions (about 6,700 typed messages across
111 long-lived chats, 52 active days). Only aggregate rates are used here; the raw analysis stays private.
Compared against Markhor `main`, [the feature gaps](2026-10-25-feature-gaps-zeron-t3.md) and
[the wave 2 specs](../specs/2026-10-25-wave-2-specs.md).

Effort: **S** = a day or two, **M** = about a week, **L** = several weeks or needs its own design.
"Who has it": Z = Zeron, T = T3 Code, none = no competitor has it.

## What the usage says

- **Many chats at once, constant switching.** Two in five messages go to a different chat than the one before,
  about two minutes apart. In over a quarter of active hours, three or more chats get typed into.
- **Short messages.** Median 11 words. A quarter are under 30 characters: "yes", "go", "merge it".
- **Status checks are a habit.** About 1 in 20 messages asks where a chat stands, what is left, or how long.
- **Shipping is typed by hand.** About 1 in 12 messages asks to commit, push, merge, open a PR or deploy.
- **Visual work is central.** One message in eight carries an image; "send screenshots" is a common ask; agents
  run thousands of browser checks to verify UI on their own.
- **People walk away.** One gap in seven between messages is over 30 minutes; a third of activity is late at night.
  The first message back is most often a ship command, a go-ahead or a status check.
- **Approvals are rare; silent blocks are not.** Auto modes cover almost every tool call. What hurts is an action
  that was blocked or done wrongly and noticed late.
- **Agents drive agents.** Most second-agent runs (mainly reviews) are started by another agent, not typed.
- **Context runs out often.** Roughly three compactions or "continue in a new chat" restarts per active day.
- **Rules get typed into chat.** "Always", "never" and "from now on" appear in about 2% of messages.

## Ideas, ranked by expected time saved

| # | Idea | Need it answers | Who has it | Effort |
|---|---|---|---|---|
| 1 | Attention inbox with inline reply | Constant switching between chats | Partial (T: Active/Settled) | M |
| 2 | Live status line per chat, and "Catch me up" | Status checks after every switch | none | M |
| 3 | Ship bar: git state and one-click push / merge / PR | Typed ship commands, unclear git state | Partial (T: PR page) | S–M |
| 4 | Suggested replies and numbered answers | Many tiny go-ahead replies | none | S |
| 5 | Turn screenshot strip, before/after, mark-up | Asking for and judging visual proof | none (Z/T capture input only) | M |
| 6 | Background work tray with time left | Asking what runs and how long | Partial (Z lanes, T sub-agent bar) | M |
| 7 | "While you were away" brief with decision buttons | Long absences, overnight runs | none | M |
| 8 | Context meter with fresh-chat hand-off | Frequent compaction and restarts | Partial (meter: Z+T) | M |
| 9 | One-click second-agent review with findings checklist | Reviews started by agents or by hand | Partial (Z PR handoff) | M |
| 10 | Blocked and undone actions feed | Silent blocks, unwanted git actions | none | S |
| 11 | `!` shell lines in the composer | Running git/gh/env commands mid-chat | Partial (both have terminals) | M |
| 12 | Save a typed rule to the project | Rules repeated in chat | none | S |
| 13 | Model and effort per role (main, sub-agents, reviewer) | Model switching and wrong sub-agent models | Partial (Z traits picker) | S–M |
| 14 | Quote-reply and point-by-point answer | Quoting parts of a reply back | Partial (Z/T diff comments) | S |
| 15 | Plain summary of a long reply | "Explain simpler", "too long" | none | S |
| 16 | Spend guard before fan-out | Worry about limits and cost | Partial (Markhor usage page) | S |

## The ideas

### 1. Attention inbox with inline reply

- **Feature:** one list of every chat that is waiting on you (finished turn, question, approval, failure),
  oldest first, across all machines. Each row shows the last reply's last lines and a small composer. `j`/`k` to move,
  Enter to send, `e` to mark seen. A single key ("next needing me") jumps to the top row from anywhere.
- **Why it beats today:** Markhor has a favicon, push and Ctrl+Tab to the adjacent chat. T3 groups chats into
  Active/Settled but you still open each one. Answering in place removes the open, scroll, read, type, switch loop
  that happens every two minutes.

### 2. Live status line per chat, and "Catch me up"

- **Feature:** each sidebar row and chat header carries one derived line: what the agent is doing now, done, or
  blocked on you, plus to-dos done/total. "Catch me up" writes a short digest of one chat or all chats since you
  last looked: what changed, what is pending, what needs a decision. It is built from Markhor's journal (to-do snapshots,
  last tool, last paragraph), so it never interrupts the agent and costs no agent turn.
- **Why it beats today:** no competitor summarises a chat for you. Asking the agent itself costs a turn, waits
  behind the running work and can derail it.

### 3. Ship bar

- **Feature:** a bar on every repo chat: branch, ahead/behind, uncommitted files, unpushed commits, PR state and CI
  checks. Buttons: Commit, Push, Merge into base (for worktree chats), Open PR, Re-run checks. Shows where the work
  lives (folder, worktree, branch, deploy if known) so you never ask "where are the changes".
- **Why it beats today:** Markhor's Publish commits, pushes and opens a PR but shows no live state and can't merge.
  T3's PR page is a separate screen. Zeron hands PR work back to the agent.

### 4. Suggested replies and numbered answers

- **Feature:** when a turn ends with a question or numbered options, show reply chips (Yes, each option, "All",
  "Not now") and number keys. For a list of questions, a reply form with one field per point. A chip sends a normal
  message, so the agent sees plain text.
- **Why it beats today:** agent question forms only cover the agent's own question tool. Most questions are plain
  text at the end of a reply.

### 5. Turn screenshot strip, before/after and mark-up

- **Feature:** collect every image an agent produced in a turn (browser and test screenshots, files it sent) into
  a strip on the turn and a per-chat gallery. Before/after slider for the same page. Draw a box on any image to send it
  back as a cropped attachment with your note.
- **Why it beats today:** Zeron and T3 capture windows as input. Nobody gathers the agent's own visual proof, so
  users ask for screenshots and scroll for them. Depends on attachments (wave 2).

### 6. Background work tray with time left

- **Feature:** a tray per chat and one across chats: running sub-agents, background shells, monitors, reviews, each
  with model, elapsed time, a progress or time-left estimate from to-dos and past runs, and Stop. Finished items fold
  into the turn.
- **Why it beats today:** Zeron's lanes and T3's sub-agent bar show children, not time left, and only per chat.

### 7. "While you were away" brief

- **Feature:** when you come back after a set idle time (or at a chosen morning hour), one page lists what each
  chat finished, failed, merged or is waiting on, with the decision buttons inline (merge, push, answer, retry).
  Also sent as one push instead of many.
- **Why it beats today:** nobody has it. Today this is a hand-written overnight report.

### 8. Context meter with fresh-chat hand-off

- **Feature:** the context meter and Compact from gap #10, plus "Hand off": the agent writes done / pending /
  decisions / open files, and Markhor opens a new linked chat in the same folder seeded with it. The old chat stays
  readable and links forward.
- **Why it beats today:** compaction loses detail silently. A linked hand-off is explicit and reviewable.

### 9. One-click second-agent review

- **Feature:** a Review button on a turn, branch or diff. Picks a reviewer agent and effort (per-project default),
  runs read-only in parallel, never blocks the chat. Findings come back as a checklist; tick some and "Fix these"
  sends them to the author chat.
- **Why it beats today:** today reviews are started by prompts and read as walls of text. The pilot found review
  doesn't raise quality on small tasks, so keep it a one-click option, not a default.

### 10. Blocked and undone actions feed

- **Feature:** a per-chat list of actions that an auto mode or a rule blocked, and git actions the agent took
  (commit, push, branch, reset), each with Allow once / Always for this project, or Undo where safe.
- **Why it beats today:** blocks are buried in tool output, and unwanted git actions are found late.

### 11. `!` shell lines in the composer

- **Feature:** a line starting with `!` runs in the chat's folder on its machine; the output becomes a block both
  the user and the agent can read. Same security design as the terminal pane (phase 6).
- **Why it beats today:** a full terminal is heavier than needed for one `gh` or `git` command.

### 12. Save a typed rule to the project

- **Feature:** when a message reads like a standing rule ("always", "never", "from now on"), offer
  "Save as project rule". It proposes a one-line diff to the project's agent instructions file; accept to write it.
- **Why it beats today:** nobody does this. Rules typed in chat are lost at the next chat or compaction.

### 13. Model and effort per role

- **Feature:** per project and per chat, set main model, sub-agent model and reviewer agent with effort. The chat
  header shows what actually ran, including sub-agents.
- **Why it beats today:** pickers cover the main model only. Wrong sub-agent models are found after the fact.

### 14. Quote-reply

- **Feature:** select text in a reply and press Reply: a quote chip enters the composer. Several quotes make a
  point-by-point reply.
- **Why it beats today:** diff comments exist (gap #11) but not comments on reply text.

### 15. Plain summary of a long reply

- **Feature:** a TL;DR toggle on long replies: three plain lines from a small model, cached per reply.
- **Why it beats today:** users ask the agent to re-explain, which costs a turn and context.

### 16. Spend guard before fan-out

- **Feature:** before a turn launches many sub-agents or reviews, show remaining limit and an estimate; set a
  per-chat cap on parallel children and on spend.
- **Why it beats today:** the usage page reports after the fact.

## Order to build

- **First (S, high return):** 4, 10, 12, then 3.
- **Next (M):** 1 and 2 together (they share the derived status), then 6 and 7 (they share the same feed).
- **After wave 2 attachments:** 5.
- **With phase 6 security design:** 11.

## Not verified

- Counts come from one user's history, deduplicated across forked chats; regex classification is approximate.
- Device (phone vs desktop) could not be told apart from the transcripts.
- Time-left estimates (6) need real run histories to be honest; show "unknown" rather than a guess.

## From the Claude desktop app (Zain's screenshot, 2026-10-25)

- **Send now on a queued message.** The queued bubble sits in the thread under the running turn with a quiet
  "Send now ⌘↵" that steers it into the turn. Passed to the wave 2 steer build (B2 label and key).
- **Live activity line.** The running turn shows what the agent is doing right now ("Writing out full SVG path
  commands for ea…"), elapsed seconds, and a ▸ to expand. Markhor shows only "Working" and the time
  (`apps/web/src/transcript/transcript-tail.tsx`). Source it from the latest thinking summary or tool title.
- **Action row on sent messages.** Time ("just now"), retry, edit, copy, bookmark. Markhor's sent bubble has only
  Cancel and dispatch-unknown recovery (`apps/web/src/transcript/user-message.tsx`). Retry and edit belong with
  wave 3 checkpoints and rewind; copy is small; bookmark can feed the find and minimap marks.
