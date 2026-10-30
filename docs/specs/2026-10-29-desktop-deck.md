# Desktop Deck: layout, states, themes

2026-10-29. Locked direction (Zain). Desktop only; the phone layout does not change.
Mockups: [Markhor desktop layouts](https://claude.ai/artifact/Ed6dHHcUDDaoTYk2KhvcdD), boards **R4 · Deck** (the target),
R4 · Status rings, R3 · Peek, R3 · Details panel, R3 · Usage island, R2 · Coming back, R2 · Wall.
Evidence: [usage deep dive](../research/2026-10-29-usage-deep-dive.md). It replaces the sidebar-of-every-chat
with a deck of the 3 to 6 chats that are live. This spec does not borrow the old Markhor look or Zeron's.

## Layout

**L1 (Must). Three regions.** Window ground, the Deck on the left (300 px, fixed), and the chat panel: a rounded
panel inset 8 px from the window edge with a 1 px line. An optional Details panel (320 px) sits right of the chat,
same panel style. Chat column floor stays 480 px (wave 2 layout spec); below it Details becomes an overlay.

**L2 (Must). Titlebar.** Traffic lights top left of the Deck. The usage island sits top centre of the window (U1).
No other titlebar chrome.

**L3 (Must). Deck, top to bottom.** Search (⌘K) and New (⌘N) icons; view pills (Deck n, Shelf n, a project
pill with its icon, filter button); the cards; footer with Shelf, Mac and VPS dots, settings.

**L4 (Must). Chat header.** Project icon, `project › title`. Right side: context ring with %, agents chip, branch
chip with ahead count, Commit, Push (primary), Details toggle. Chips are the round pills from R4.

**L5 (Must). Composer.** Quick chips above it (`Yes, …`, Continue, Commit and push) and a hint line
(`!` shell, `>` quote, `/` skills). Footer chips: model with its agent mark, effort, mode, machine. Right: attach,
Stop (red square, Esc), send (round, primary). `Yes, …` prefills "Yes, " and keeps the cursor.

## Deck cards

**D1 (Must). Card anatomy, three lines, nothing more.**
1. Project icon (D4), project name (and `· VPS` when remote), time on the right.
2. Title, one line, ellipsis.
3. Status ring with its word (S2), then the steps bar (one segment per to-do, accent colour), then the agent mark.
A Needs you card adds the question as a muted line and puts Yes and No on line 3. A Failed card shows the
short reason ("2 of 48 tests") instead of the steps bar. A Done card shows `+added −removed`.

**D2 (Must). Fixed slots.** Cards never reorder by status. ⌘1 to ⌘6 always open the same card. You reorder by drag.
Cap is 6 (setting: 3 to 9). The open chat has an accent outline.

**D3 (Must). Next up.** ⌘J opens the chat that needs you, oldest wait first; then failed; then done and unread.

**D4 (Must). Project icon, first match wins** (same as T3: `t3code/apps/server/src/project/ProjectFaviconResolver.ts:39-52`):
1. `favicon.svg/.ico/.png` in the repo root, `public/`, `app/`, `src/`, `src/app/`.
2. The running dev server's favicon.
3. Your override: two-letter monogram on a 14% tint of a project colour, or a lucide icon in a project colour.
4. Fallback: grey folder-with-code icon.

**D5 (Must). Agent marks.** Real marks for Claude Code, Codex, OpenCode, pi at 13 px. Never text names on cards.

## States

**S1 (Must). Two parts replace snoozed, settled, auto-settled, woke.**
- **Status**, set by the agent: Queued, Working, Needs you, Done, Failed, Stopped.
- **Place**, set by you: on the Deck or on the Shelf. A shelved chat can carry a return time.

| Today | New |
|---|---|
| snoozed until a time | Shelf with return time |
| snoozed until new output | Shelf; new output brings it back |
| settled | Shelf |
| auto-settled | A read Done chat moves to the Shelf after 2 hours quiet (setting) |
| woke | Came back to the Deck, with a reason tag (`back: tests failed`) |

`ConversationMarks.snooze` (`crates/contract/src/conversation-marks.rs:16`) already covers "shelf until" and "until
new output". Deck membership and slot order need a new mark. Contract change: ask the integrator (AGENTS.md).

**S2 (Must). Status rings** (R4 · Status). 14 px, 16 px viewBox, colour plus shape:
- Queued: grey ring.
- Working: blue ring with a pie inside that fills by steps done (pie r 2.5, stroke 5, dash = fraction × 15.71).
- Working with no plan: dashed blue ring, slow turn (off under reduced motion).
- Needs you: amber ring with a filled dot.
- Done: filled green circle, check cut out. Failed: filled red, ×. Stopped: filled grey, dash.
- Shelved: dotted grey ring.
Plan steps in the chat use the same set. Pills are **quiet**: ring plus plain word, no fill.

**S3 (Must). Back to the Deck.** A shelved chat returns when it asks you, fails, finishes a turn, a sub-agent
reports, or its return time comes. If the Deck is full, the oldest read Done card is shelved to make room.

## Chat area

**C1 (Must). Plan card.** Ring, "Plan 4 of 7", elapsed and time left on the right, then the steps with rings.
**C2 (Must). Changes and preview.** Files changed with counts, dev server dot and URL, latest screenshot, Open
app, Open in editor. Background agents as one quiet line: ring, name, what it does.
**C3 (Must). Turn origin.** Turns an agent started (sub-agent, CI, schedule) say so in a faint line above.

## Overlays and panels

**P1 (Must). Peek.** Hover a card 400 ms or press Space on a focused card. A 460 px card next to the Deck: header
with project icon, title, status; agent, machine, context; last exchange; the question with Yes (Y), No (N); a
reply field (↵ sends). Keys: ⌘O open, ⌘\ open beside, ⌘E shelve, Esc close. The open chat dims behind it.

**R1 (Must). Details panel (⌘I).** Closed by default. Clicking the context or agents chip opens it at that section.
Order: context (big %, split bar system / files / chat, turns until compaction), background agents, to-dos,
changes, dev server last (Logs, Open, screenshot).

**U1 (Must). Usage island.** Black pill at top centre: agent mark, 5-hour %, small bar, time to reset. Click or ⌘U
drops it open: large 5-hour % and reset time, then Claude week, Codex week, this chat's context. Flat black, no glow,
in every theme.

**A1 (Must). Coming back.** After 30+ minutes idle (no input, or app in the background), you land on the chat you
left. The Deck shows an "Away 2h 14m · 6 changed" box with Catch up (⌘J walks changed chats, most urgent first)
and Summary (full away view). Changed cards get a dot and a reason tag; the open chat gets a "New since you left"
line.

**W1 (Should). Wall (⇧⌘D).** The Deck's cards shown large in a 3-column grid. Only the selected tile has a reply
field; tiles show buttons only when a decision is waiting. Arrows move, ↵ reply, ⌘O open, Esc back.

**V1 (Should). Two chats side by side.** ⌘\ from peek, or drag a card to the right half.

## Tokens and themes

**T1 (Must). Roles.** Components use roles only (`apps/web/src/theme/README.md`). New built-ins Night, Dusk, Paper
are seeds through `theme-derive.ts`: ground = [ground, panel, raised], ink = [text, muted, faint], accent, tones =
[working, needs you, failed, done] (that order). Card and line values below are targets; if derive misses them by
more than a shade, add roles. Contrast tests must pass (text 4.5:1).

| Role | Night | Dusk | Paper |
|---|---|---|---|
| ground | #0b0c0e | #12131a | #eceef1 |
| panel | #111214 | #171923 | #ffffff |
| card | #151619 | #1c1e29 | #ffffff |
| raised | #1c1e22 | #232635 | #f2f3f5 |
| line / strong line | #1f2125 / #2c2f35 | #262938 / #343849 | #e1e4e8 / #cdd2d8 |
| text / muted / faint | #e7e8ea / #a3a7ae / #8a8f98 | #e6e7ef / #a7aabd / #8e92a6 | #15171a / #4f555e / #626973 |
| accent | #45c2a8 | #a596f7 | #0a7563 |
| working / needs you | #8db4fa / #ecbb63 | #8fb2ff / #f0c06a | #1f5bd6 / #965800 |
| done / failed | #6fcb98 / #f38b80 | #74d0a0 / #f68f86 | #1b7742 / #bf3428 |
| primary button | text on ground | text on ground | #15171a, white text |

Accent marks the open card, progress, links and the current plan step. Buttons are never accent.
Project colours: violet #a48af5, teal #45c2a8, blue #7aa7f7, orange #f09a5b, pink #e98bb5, amber #e8b04e.

**T2 (Must). Type.** IBM Plex Sans 400/500/600 for UI, IBM Plex Mono for counts, times, branches, code. Self-host
(OFL). Body 14/22, cards 13.5, meta 12, faint meta 11.5.

**T3 (Must). Roundness** (setting `markhor.roundness`, default Round). Swaps radius variables only.

| Variable | Sharp | Soft | Round |
|---|---|---|---|
| card | 4 | 10 | 14 |
| chip, view pill | 4 | 8 | full |
| button | 4 | 7 | full |
| chat panel | 6 | 12 | 16 |
| composer | 6 | 14 | 20 |

Send stays a circle in every setting. The usage island stays a pill.

**T4 (Must). No glows, gradients or neon.** Shadows only under peek and island.

## Keys

New actions go in `apps/web/src/shortcuts/shortcut-actions.ts`; rebindable unless noted. Checked against today's
defaults.

| Action | Key |
|---|---|
| Next up | ⌘J |
| Open card 1–6 | ⌘1–⌘6 (existing jumps, now Deck slots) |
| Peek focused card | Space |
| Open from peek / open beside / shelve | ⌘O / ⌘\ / ⌘E |
| Yes / No in peek or Needs you card | Y / N |
| Details panel | ⌘I |
| Usage island | ⌘U |
| Wall | ⇧⌘D |
| Stop the running turn | Esc in the composer when no menu is open (new; fixed key, not rebindable) |

⌘J and ⌘1–⌘6 are browser-reserved on web (`shortcut-reserved.ts`); the desktop app gets them.

## Build order

1. Tokens: Night, Dusk, Paper built-ins; roundness setting; Plex fonts.
2. Status model and rings (S1, S2), Deck mark (contract ask first).
3. Deck with cards, view pills, next up, slots (L3, D1–D5).
4. Chat header, plan card, changes card, composer chips (L4, L5, C1–C3).
5. Peek, Details panel, usage island (P1, R1, U1).
6. Coming back (A1), then Wall and side by side (W1, V1).

## Open

- Deck cap default 6 and auto-shelve after 2 hours: confirm after a week of use.
- Contract: a Deck mark with slot order, and a back-reason on wake. Integrator decision.
- Agent marks: confirm each tool's logo use is fine.
