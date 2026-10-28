# Usage deep dive: how Zain works with agents

2026-10-29. Goes deeper than [the 2026-10-25 note](2026-10-25-ux-ideas-from-usage.md). Only counts, rates and
short paraphrased patterns appear here. No message text is quoted.
## Data and method

| Item | Value |
|---|---|
| Claude Code transcripts | 4,283 session files, 1,614 project folders, 2026-06-21 to 2026-10-28 |
| Typed messages kept | 12,064 (from entries marked as human origin; tool results, sub-agent prompts, hooks, task notifications dropped) |
| Active days | 102 all-time; 10 in the last 14 days (Oct 15 to Oct 28, 1,066 messages) |
| Codex sessions | 457 sessions, 495 user-role messages. Only 1 was typed in a composer; the rest are started by agents (exec, review). Zain does not chat in Codex. |
| Classification | Keyword rules, then I read about 100 samples by hand and tightened the rules for context, agents and dev-server. Rates are +/- a few points. |

Limits: pre-September sessions lack an origin tag (undercount); status/ask rules cap at 25 words (floors).

## 1. Most frequent kinds of interaction

Each message gets one primary kind (first match wins). The "any" column counts every kind a message touches.

| Rank | Kind | All time | Last 14 days | Any-label, all time |
|---|---|---|---|---|
| 1 | Question or "what do you think" | 3,489 (28.9%) | 280 (26.3%) | 44.9% |
| 2 | Plain instruction / next task | 2,862 (23.7%) | 261 (24.5%) | n/a |
| 3 | Design / UI feedback | 1,185 (9.8%) | 101 (9.5%) | 14.9% |
| 4 | Ship (commit, push, merge, PR, deploy) | 1,177 (9.8%) | 97 (9.1%) | 10.1% |
| 5 | Screenshot / image / recording | 900 (7.5%) | 66 (6.2%) | 14.9% |
| 6 | Correction or bug report | 655 (5.4%) | 62 (5.8%) | 7.4% |
| 7 | Short go-ahead ("yes", "go", "ok") | 606 (5.0%) | 62 (5.8%) | 5.0% |
| 8 | `!` shell line | 392 (3.2%) | 54 (5.1%) | 3.2% |
| 9 | Status ping | 315 (2.6%) | 34 (3.2%) | 2.8% |
| 10 | Dev server / preview / run it | 173 (1.4%) | 16 (1.5%) | 1.5% |
| 11 | Quote-reply | 165 (1.4%) | 22 (2.1%) | 1.4% |
| 13 | Asks about background agents | 25 (0.2%) | 4 | 0.2% |
| 14 | Asks about context | 13 (0.1%) | 3 | 0.1% |

Other rates that cut across the table:

- Message length: median 11 words (10 in the last 14 days). 12.5% are 3 words or fewer.
- 9.7% of messages carry an image (1,168 messages, 1,523 images). Last 14 days: 9.2%.
- 12% of messages start with a go-ahead word and then add direction ("yes, and also ..."). Add the 5%
  that are only a go-ahead and about 1 message in 6 is a go-ahead of some kind.
- Ship split (messages that mention each): merge 35%, deploy/release/publish 28%, PR 24%, commit 22%,
  push 18%. In the last 14 days push (48%) and commit (36%) lead; merge fell to 12%.
- Correction split: bug or "still broken" 50%, "no, not that" 30%, "why did you do that" 10%.
- Stop key: 475 "request interrupted" entries, about 4 a day, 4% of typed volume. This is a top-10
  action nobody listed before.
- About 6% name a model or other agent (Sol, Codex, GPT, GLM, Opus, Sonnet). About 4% talk about usage,
  quota or limits. About 4% mention tests, typecheck or CI.

Status is smaller than the earlier note said; questions and design talk are the bulk. Questions and design talk are the bulk of the work.
## 2. Status checking

| Measure | All time | Last 14 days |
|---|---|---|
| Status pings | 337 | 34 |
| Per active day | 3.3 | 3.4 |
| Per active hour | 0.29 | 0.32 |
| Words, median | 6 | 6.5 |
| Words, 5 or fewer | 44% | 47% |

**What he wants to know** (messages can match more than one):

| Want | All | Last 14 |
|---|---|---|
| General progress ("how are we doing") | 49% | 59% |
| Time left ("how long") | 15% | 21% |
| Is it done yet | 13% | 15% |
| Where is a thing (a file, a screenshot, a repo) | 12% | 3% |
| Tests / checks / build passing | 6% | 12% |
| What is left or next | 5% | 3% |

**When he asks:**

- Time since his last message in the same chat: median 8 minutes (11 in the last 14 days). 39% inside 5 minutes,
  33% between 5 and 30, 28% after 30. So most pings come while the agent is still working, not after a gap.
- After a chat switch: 46% of pings are the first message after jumping from another chat, but 42% of all
  messages are switch-ins, so a switch alone does not raise the odds (3.4% of switch-ins vs 2.9% overall).
- After a long gap the odds double. Status is 5.8% of the first message after being away from every chat
  (over 30 minutes), 6.2% for the first message back into a chat, against 2.9% overall.
- He almost never asks the status of a brand new chat (1.5% of pings).

Read: a cheap "how far" check on a running turn, about three a day. It should be one glance, not an agent turn.
## 3. Parallelism and warm chats

| Measure | All time | Last 14 days |
|---|---|---|
| Chats typed into per active day (median / mean) | 3.5 / 4.0 | 4.0 / 4.3 |
| Messages that go to a different chat than the one before (gaps up to 30 min) | 41.6% | 32.8% |
| Time between switching messages, median | 1.1 min | 1.4 min |
| Chats typed into per active hour, mean / median / p90 | 2.0 / 1 / 4 | 1.8 / 1 / 3 |
| Active hours with 2+ chats | 47% | 48% |
| Active hours with 3+ chats | 24% | 18% |
| Active hours with 5+ chats | 8% | 2% |
| Chats with a message within 15 minutes either side, median | 3 | 2 |
| Messages per active hour | 9.9 | 9.6 |

**Warm and cold** (201 chats all-time, 31 in the last 14 days):

- A chat is "warm" in bursts. Within one chat, 38% of gaps are under 2 minutes, 71% under 10, 87% under 30,
  and 3.7% are over 2 hours.
- A burst (messages less than 30 minutes apart) has a median of 3 messages and lasts 26 minutes (31 recently).
  The longest 10% last over 100 minutes (126 recently).
- 42% of chats are one burst and never touched again (58% in the last 14 days).
- 45% of chats come back after 2 hours or more (36% recently), and 14% after more than a day (10% recently).
  The typical return is 4.9 hours later; the slowest 10% return after about 23 hours.

## 4. Dev servers and previews

Typed asks are rare: about 185 messages (1.5%) ask to run, open or preview an app. Screenshots are the
bigger pull: 14.9% of messages mention or attach one, and 9.7% carry one.

Agents do the checking themselves. Tool calls by kind (all time / last 14 days):

| Tool group | Calls | Chats | Last 14: calls / chats |
|---|---|---|---|
| Browser pane tools (navigate, click, screenshot, read, JS) | about 7,500 | 74 | 700 / 13 |
| Playwright | 2,588 | 29 | 298 / 8 |
| Dev server start/stop/logs (`preview_start` and friends) | 2,025 | 81 | 63 / 10 |
| Screenshot calls (computer-use style + take-screenshot) | 2,047 | n/a | 216 |
| Any preview or browser tool | n/a | 100 | 19 of 31 active chats |

Read: visual proof is normal. Show the running server and latest screenshot unasked.

## 5. Context and background agents

| Signal | Count | Rate |
|---|---|---|
| Typed question about context or "new chat" | 13 | 0.1% |
| `/compact` run | 139 all time, 5 in last 14 days | about 1.4 per active day, falling |
| Typed question about what agents are doing | 25 | 0.2% |
| Agent tool calls (sub-agents started by agents) | 6,181 in 117 chats | |
| Messages sent between agents | 1,676 in 55 chats | |
| Task notifications back into chats (wake-ups) | 6,632 all time, 205 in last 14 days | |

Read: few typed asks, but glances leave no trace (see "Limit of this study"). 6,632 wake-ups start turns he did not
type, so "started by an agent" and "what is still running" belong on screen; 4% talk about quota.

## 6. First message after a long gap (over 30 minutes)

Two views: back at the desk after 30+ minutes away from every chat (657, 5.6% of messages), and back into one chat (873).

| Kind | Back at desk | Back into a chat | Last 14, at desk |
|---|---|---|---|
| Question or opinion | 30.4% | 35.3% | 27.5% |
| Plain instruction | 22.4% | 19.1% | 19.6% |
| Ship command | 13.9% | 11.1% | 19.6% |
| Design feedback | 8.5% | 9.2% | 5.9% |
| Screenshot / image | 7.5% | 5.8% | 9.8% |
| Status ping | 5.8% | 6.2% | 7.8% |
| Correction | 5.0% | 5.3% | 3.9% |
| Short go-ahead | 3.7% | 4.4% | 2.0% |

Read: he returns with a question or ship command, not a go-ahead. Status doubles and ship rises right after a gap.

## 7. Surprises that a UI should serve

1. **Late hours.** 35% of messages land midnight to 6 am (45% recently): dark theme, quiet nights, a morning summary.
2. **Stop is a top action.** 475 interrupts, about 4 a day. Stop must be one key and instantly visible.
3. **He already quote-replies by hand.** 165 messages (2.1% recently): a real habit.
4. **`!` shell lines are real:** 392 (5% recently), mostly `cd`, `rm`, `ssh`, `docker`, `pnpm`, `gh`.
   Remote machine and container work, not git. The composer needs this on the chat's machine.
5. **Images go in, not just out.** 1,523 images sent, about 1 message in 10. Paste, drag and a screenshot
   shortcut have to be fast, and bug reports ("still broken") travel with an image.
6. **Go-ahead plus direction.** One in eight messages starts with "yes" and then adds an instruction.
   Chips that send only "yes" cover under half of go-aheads; the composer should prefill "Yes, " and keep the cursor.
7. **Bug reports are half of all corrections.** "Still broken" and error pastes dominate; "no, I meant" is
   only 30%. Pasted errors and screenshots should attach cleanly with the chat and turn that caused them.
8. **Codex is not a chat for him.** 457 sessions, 1 typed: show it as a child result, not a primary tab.
9. **Merge is falling, push and commit rise** (merge 12%, push 48% recently). Put commit and push first.
10. **Wake-ups are noisy.** 6,632 task notifications started turns he did not type.

## Where the earlier note was off

Status is 1 in 30 to 35, not 1 in 20. `/compact` is about 1.4 a day and fading, not three. The first message back
is a question (30%) or instruction (22%) before ship (14%); a go-ahead is only 4%.

## Limit of this study

It only sees typing. Glancing at a context meter or a background-agent list leaves no trace, so low typed
counts there do not mean low use. Zain looks at both (2026-10-29); both stay visible.

## What the desktop UI must make one glance or one key away

Ranked by how often the need shows up and how much it costs to do by hand today.

| Rank | Need | Evidence | Shape |
|---|---|---|---|
| 1 | **Jump between 3 to 5 live chats in about a minute** and see which one needs me | 42% of messages switch chats, 1 to 2 minutes apart; 48% of hours use 2+ chats | Chat rail with state dots, `Ctrl+Tab`-style cycle, "next waiting" key |
| 2 | **Progress and time left per chat, without asking** | ~3 status pings a day, 6 words, 64% about progress or time or done | One live line on each rail row and chat header: doing now, to-dos done/total, elapsed |
| 3 | **Fast composer: paste or drag an image, quote a reply, prefill "Yes,"** | 9.7% carry images; 12% start with a go-ahead then direction; 165 hand-made quotes | Image drop, quote chip from selected reply, one key to send "yes" |
| 4 | **Stop, always visible** | 475 interrupts, about 4 a day | Stop button and key on every running turn |
| 5 | **Ship in reach: commit, push, PR, merge, with git state** | 10% of messages; jumps to 14 to 20% right after a gap | Bar showing branch, changes, ahead/behind, PR; push and commit first |
| 6 | **Latest screenshot and running app per turn** | 14.9% mention or attach images; agents take 2,000 screenshots and start 2,000 server calls | Turn image strip, "open the app" button, running-server badge |
| 7 | **Since-you-left strip after 30+ minutes** | 657 returns; status doubles, ship rises; 35% of messages after midnight | Per-chat 3-line summary and who finished, with Ship and answer in place |
| 8 | **Inline `!` shell on the chat's machine** | 392 lines: ssh, docker, cd, rm, pnpm | Composer line starting `!`, output stays in the chat |
| 9 | **Who woke this chat: you or an agent** | 6,632 notifications; 6,181 sub-agent calls | Label turns by origin; count of running children in the header |
| 10 | **Context and background agents, always visible** | Zain looks at both; typing does not show glances | Context per chat in the header; agents with what each is doing |
| 11 | **Limits and model at a glance** | 6% name a model, 4% talk about quota | Header chip: model, effort, usage left |
| 12 | **Bug report builder: image plus pasted error plus chat link** | Half of corrections are "still broken" | Paste target that keeps error text and image together |

