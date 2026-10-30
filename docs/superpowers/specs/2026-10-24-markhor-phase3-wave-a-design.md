# Markhor phase 3, wave A: sidebar, cards and polish

Status: **approved to build** (2026-10-24). Finishes phase 3. Web only, plus one small contract field.

## Why

Zain wants the desktop to feel like the best of Claude Code, Codex and T3 Code: a clean sidebar, quiet status
signals, cards that read well, and commands he can run from a code block, including on the phone. References are
in `design/inputs/` and the clickable prototype is the "Markhor layout experiments" artifact.

## Goals

- A new sidebar look that works with today's flat chat list and is ready for phase 4's project grouping.
- The question card restyled to `design/inputs/question-card-reference.png`.
- A Run button on shell code blocks that asks the chat's agent to run the command.
- The polish pass from the phase 3 spec (section 5).

## Non-goals

- Grouping chats by project, branch or worktree on rows, the session panel, the diff pane: phase 4 (wave B).
- Context use, compaction, connectors, background tasks, a real terminal: later (wave C, phase 6).
- Light theme changes beyond keeping today's light theme working.

## Anti-goals

- Any bench gate getting worse. Switching, scrolling and streaming numbers are re-measured at the end.
- A Run button that runs anything without the agent's own permission rules applying.

## 1. Sidebar

- **Rail**, 56 px, left of the sidebar: Chats and Search at the top, Settings at the bottom. Only modes that exist
  today; Artifacts and Routines join when they do. On the phone the rail folds into the drawer header.
- **Top of the sidebar:** the app name with the connection dot, then New chat (⌘N) and Search (⌘K) rows.
- **Rows, one line** (Claude style): the title, then at most one quiet signal on the right:
  - running: an accent dot;
  - needs answer or needs approval: a small amber pill with that text;
  - unread: a small white dot.
- **Settled fold:** chats that are idle, need nothing, and had no activity for 3 days fold into "Settled (n)",
  closed by default and remembered per device.
- Everything the sidebar does today keeps working: rename (double-click, menu), preload on hover, ⌘1–9, Ctrl+Tab,
  ⌘↑/↓, search, the attention title count.

## 2. Needs answer vs needs approval

`ConversationSummary` gains `attention: "approval" | "question" | "recovery" | null`, set when `status` is
`needs_attention` ("recovery": a run's outcome is unknown after a crash).
New golden fixture, Rust and TS readers, and the sidebar pill uses it, so unopened chats show the right label.
This is the only server change in wave A.

## 3. Question card

Match the reference: the question in a header band; one full-width row per option with its radio or checkbox,
label and grey description, divided by thin lines; "Other" as its own row with a text field; Skip and Submit
bottom right, Submit showing ⌘↵; a "Needs your input" pill under a pending card. Keyboard behaviour stays as built.

## 4. Run button on code blocks

- Shown on fenced blocks tagged `bash`, `sh`, `zsh`, `shell` or `console` in assistant replies, next to Copy.
- Tapping it opens a small confirm sheet with the command. Confirming sends a normal message to the same chat:
  "Run this command and show me the output:" followed by the block. It queues like any message.
- The agent runs it under its own permission mode; the output arrives as a normal tool block. No new endpoint.
- A per-device setting turns the confirm sheet off. Default on.

## 5. Composer

- Footer row under the composer: the chat's agent and model as a label (the agent is fixed per chat today), and
  the environment name. Phase 4 adds folder, branch and worktree chips here.
- The send button and queue behaviour stay as they are.

## 6. Polish pass

Spacing and type rhythm; distinct states for queued, running, waiting on you and done; empty and error states
(no chats, lost connection, failed send); focus rings and hover states consistent in light and dark; the phone
drawer and the composer sitting above the keyboard. Screenshots before and after, desktop and phone 375 px.

## 7. Craft details

Zain's bar: it must not feel like a generic app. Small, quiet touches that show care. Each one is subtle, never
decoration for its own sake, and honours `prefers-reduced-motion` and screen readers (`aria-hidden` on art).

- **ASCII art, monospace, muted:**
  - empty states: no chats yet gets a small raked-sand "zen garden" in box and wave characters with one line
    under it ("Nothing here yet. Start a chat."); a chat with no messages gets a quieter one-liner;
  - lost connection: a tiny unplugged-cable drawing beside "Reconnecting…" with the retry countdown;
  - the 404 / unknown chat page and the server error page each get one small drawing;
  - the bottom of a finished long chat ends with a faint `· · ·` rule, not just whitespace.
- **Running state:** a braille spinner (`⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`) in monospace next to "Working", with a live elapsed
  timer in tabular numbers; when the run ends it settles to "Worked for 4m 12s".
- **Motion:** hover and press at 120–160 ms ease-out; cards enter with a fade and a 2 px rise; the sidebar's running
  dot breathes slowly; nothing shifts layout. All of it off under reduced motion.
- **Numbers:** tabular figures everywhere numbers change (timers, counts, +/− lines, percentages).
- **Time:** relative ("2m", "3h", "Tue") in lists; the exact time on hover.
- **Keyboard:** shortcuts shown as small `kbd` chips on hover in menus and buttons (⌘N, ⌘K, ⌘↵, 1–9 on options).
- **Code blocks:** a quiet header with language and line count; Copy turns into a check and "Copied" for 1.5 s.
- **Text:** caret and selection tinted with the accent; thin, dark scrollbars that appear on hover.
- **Attention:** the favicon gains a small amber dot when a chat needs you, next to the existing title count.
- **Voice:** short, plain, a little warm. "Queued. Sends when the current run ends." Never "Oops!", never emoji.

Each detail ships in the before/after screenshots so it can be judged, and any one Zain dislikes gets cut.

## Constraints

ENGINEERING.md rules hold: 200 lines per file, kebab-case domain names, `/* */` comments of 8 words or fewer,
no new dependencies, no `any` or casts. Every new UI piece is keyboard reachable and passes 4.5:1 contrast.

## Done means

- web typecheck, lint, format, tests and build pass; Rust fmt, clippy and tests pass for the contract field;
- the full bench runs and every gate still passes;
- before and after screenshots are in `apps/web/docs/screenshots/`;
- the sidebar, question card and Run button are tried in the browser against the fake agent.

## Calls made for Zain to check

- One-line rows by default (you liked Claude's clean sidebar); two-line rows wait for phase 4's branch data.
- Rail shows only Chats, Search and Settings until other modes exist.
- "Settled" means idle, needing nothing, and quiet for 3 days.
- The Run button goes through the agent, not a shell; the confirm sheet is on by default.
