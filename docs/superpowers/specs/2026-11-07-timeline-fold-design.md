# Chat timeline: turn fold and clear tool rows

Piece 4 of 4 from the 2026-11-07 chat-polish request. Zain: "take a look at how t3 renders chat I want to show or
render stuff like that".

## Today (web, `apps/web/src/transcript`)

- Consecutive tool and reasoning blocks (2 or more) fold into a closed group with a summary like "Thought 2 times ·
  ran 3 commands · edited 2 files" (`tool/tool-groups.ts`, `tool-summary.ts`). A single tool is its own row.
  Assistant text between tools stays visible, so a long turn is a wall of narration, groups and code.
- A tool row is a title from `activity-tool-label` plus a Running/Error chip; opening it shows raw Input and Output
  `<pre>` blocks (`tool/tool-block.tsx`). No icon per kind, no command shown as a command, no file path with
  +/− counts, no "open diff".
- Kind and paths are guessed in the browser from the tool name and a regex over a 4 KB input preview that may be
  cut (`tool-summary.ts:8-57`).
- After the turn: a "Worked for X" line and the turn's changes.

## What T3 does (`~/explore/t3code`, reference only)

- Once a turn has finished, everything but the final assistant message folds behind one muted row
  "Worked for 2m 3s" with a chevron (`apps/web/src/components/chat/MessagesTimeline.logic.ts:1109-1218`,
  `MessagesTimeline.tsx:1652-1684`). Never folded: failures, the running turn, interrupted turns (auto-open),
  pending approvals.
- Inside, consecutive work merges into groups with summaries ("Ran 3 commands", "Read 2 files", "Changed N files",
  top two kinds) (`packages/client-runtime/src/work-log/presentation.ts:477-610`); a running group shows only its
  latest call as a live row with a text shimmer (`MessagesTimeline.logic.ts:1975-1995`, `index.css:551-575`).
- A work row: 16 px kind icon (eye read, square-pen edit, terminal command, globe web, search, hammer MCP, wrench
  other, brain reasoning, bot agent), truncated label, timestamp on hover, chevron
  (`TimelineWorkEntryRow.tsx:399-512`, `TimelineWorkEntryRow.logic.ts:12-52`). Expanded: command shows a shell
  block and output; file change shows path, +N/−N and "Open diff"; searches list results; MCP args as key/values
  (`V2ItemInspector.tsx:256-382`). Failure: faded red icon + trailing ×. Success has no mark.

## What we build

### Server: tool facts (contract change)

At `record_tool_call` (`crates/server/src/run/run-tools.rs`), before the input is cut to 4 KB, a pure function
`tool_facts(name: &str, input: &str) -> ToolFacts` in `crates/contract` reads the full input once:
`ToolFacts { kind: ToolKind, target: Option<String>, added: Option<u32>, removed: Option<u32> }`, with
`ToolKind = read | edit | command | search | web | mcp | agent | todo | plan | other`.
- `target`: the one-line thing the row shows: the command (first line, ≤ 200 chars), the file path, the search
  pattern, the URL, the MCP `server.tool`, the subagent description.
- `added`/`removed`: for edits, line counts from the input (Claude Edit `old_string`/`new_string`, MultiEdit,
  Write = all added; Codex `apply_patch` hunks; others none).
- Tool names per harness: read our adapters' `ToolCall` emitters (Claude, Codex, OpenCode, ACP, Pi, Cursor) and
  T3's `TimelineWorkEntryRow.logic.ts` for the mapping; unknown names are `other` with `target` = null.
- Stored on the tool block (new columns, serde defaults so old blocks read as `other`/null), sent on
  `run.tool_call` and in block lists. Rebuild from journal recomputes them.

### Web: turn fold

- A finished turn (run ended `completed`) shows: the user message, one row "Worked for 2m 3s" (chevron, muted,
  duration from the run), then the final assistant text and the turn's changes. Everything else of that turn
  (intermediate assistant text, reasoning, tools, groups, todo snapshots) is inside the fold, collapsed by default.
- Never folded: the running turn, a failed or interrupted turn (shown open), pending approvals or questions (they
  stay visible, and a turn with one is not folded), the plan card (stays visible), compaction dividers.
- Fold state per turn is remembered for the session; Find (the app's find bar) opens folds that contain a hit.
- A setting in Settings → Chat: "Show work after a turn" (Folded / Open), default Folded.

### Web: work rows

- Row: kind icon (16 px, muted), label = verb + target ("Ran `pnpm test`", "Read `src/app.ts`", "Edited
  `src/app.ts` +12 −3", "Searched `useQuery`", "Fetched example.com", "Called `github.create_issue`",
  "Started agent: review"), timestamp on hover, chevron. Running: label with the existing shimmer, no spinner.
  Failure: faded red icon and a trailing ×; success: no mark.
- Expanded: command → the command in a shell block, then output (existing preview + "Load full output");
  edit → path, +/− and an "Open diff" link that opens the Diff pane at that file; read → path and the output
  preview; search/web → output preview; MCP → arguments as key/value rows, then output; other → today's
  Input/Output.
- Groups: consecutive work merges as today, summary from `ToolFacts` kinds (top two kinds, T3 wording: "Ran 3
  commands · edited 2 files"). A running group shows its latest call live and the rest folded.
- Reasoning rows keep "Thinking"/"Thought" with a one-line preview.

## Budgets

- Folding a 200-block turn: no main-thread task over 50 ms; the fold summary is computed once per turn change, not
  per render. Transcript scroll stays smooth (existing virtualisation; folded content is not mounted).
- No new dependencies.

## Non-goals

- Streaming command output while running (T3's live output panel). Debt.
- T3's `toolCallVisibility` modes beyond the one setting above.
- Mobile apps' rendering (they read blocks through mobile-core; must decode the new fields with defaults, nothing
  else).

## Anti-goals

- Hiding anything the user must act on, or hiding a failure.
- Left accent lines, cards around tool rows, spinners.
