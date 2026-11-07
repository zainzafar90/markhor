# Right panel (Details) like Claude's

Piece 3 of 4 from the 2026-11-07 chat-polish request. Zain sent a screenshot of the Claude desktop app's right
panel: "check the sidebar on claude its really simple dude", "you can even copy t3 for that" (T3 is MIT; any code
taken from it gets a line in THIRD_PARTY_NOTICES.md).

## The reference (Claude desktop, from Zain's screenshot)

One column, no cards, hairline separators between sections, small plain section titles:
- **Environment:** laptop icon + "This computer" (right: one text action); folder icon + `markhor · ~/projects/fun`
  (name, then muted parent path); branch icon + `main`; a toggle row.
- **Context ⌄:** "10% used" left, "98.7k / 1M" right, a thin bar, then a breakdown list (we do not have the
  breakdown, see non-goals).
- **Changes:** one row: diff icon, `+3 −0` in green/red, right: one button ("Create PR").
- **Connectors:** one row per connector with an action ("Authenticate"), "Show more".

## Today (`apps/web/src/details/details-panel.tsx` and siblings)

Sections Context (big % + bar + "12K of 200K" + "Compact now"), Changes (file list, "+44 more · View diff"),
"Commit and push" (branch → base, "46 uncommitted" chip, five buttons: Commit, Push, Open PR, "Commit, push &
create PR", Branch), Worktree row, Session fold. It is busy: the ship block alone has five buttons, and nothing
says which machine or folder this chat runs in at the top.

T3 reference: `~/explore/t3code/apps/web/src/components/chat/ThreadDetailsPanel.tsx`, `ThreadDetailsSection.tsx`,
`ThreadDetailsControl.tsx`, `threadDetailsPanelStyles.ts`.

## What we build

Order, top to bottom; each section only when it has something to show:

1. **Environment**
   - Machine row: laptop icon (server icon for a remote host) + environment label; right: connection state in
     muted text only when not online ("Offline", "Reconnecting").
   - Folder row: folder icon + project name, then ` · ` and the parent path shortened with `~` in muted text,
     truncated from the left when long; click copies the full path (existing copy button behaviour).
   - Branch row: branch icon + branch name; muted suffix "worktree" when the chat is in a worktree; right: `⋯`
     menu holding today's worktree actions (from `details-worktree.tsx`).
2. **Context** (title with a chevron that folds the section; fold state remembered per device)
   - "N% used" left, "used / window" right (`98.7k / 1M` formatting: k and M, one decimal under 100k).
   - Thin bar (4 px, rounded) in the accent colour; amber over 80 %, red over 95 %.
   - "Compact" as a small text button under the bar, right-aligned, only when the agent supports it.
   - No window reported: "98.7k used" and no bar.
3. **Changes**
   - One row: diff icon, `+N −M` (green/red), muted "· K files"; the row opens the Diff pane.
   - Right: exactly one button, the next step: "Commit" (uncommitted changes), "Push" (ahead of remote),
     "Create PR" (pushed, no PR), "PR #N" (open PR, opens it). A `⋯` next to it holds every other ship action
     that exists today (commit and push, commit push and create PR, new branch), so nothing is lost.
   - No changes: the section is hidden.
4. **Tasks** (todos), **Agents** (subagents), **Dev server** (scripts): existing sections restyled to the same rows.
5. **Session**: the existing fold at the bottom, same row style.

Visual rules (all sections): no cards or boxes, 1 px hairline between sections, section title 13 px medium in the
secondary text colour, rows 32 px tall with 16 px icons in the muted icon colour, 13 px text, right-aligned actions
as plain text buttons or one small pill for the primary. Light and dark both. No left accent lines.

Phones: the panel is a sheet; the Changes primary button and its `⋯` keep commit and push in reach (today's
reason for the separate ship block).

## Non-goals

- Context breakdown by category (Messages, MCP tools, ...): agents do not report it to us. Debt.
- Connectors (the agent's MCP servers and their auth state): needs adapters to report MCP status (Claude's
  `system/init` lists `mcp_servers` with a status). Debt, a feature of its own.
- Remote Control toggle: Claude-app specific, no equivalent.

## Anti-goals

- Losing any action that exists today (every ship and worktree action stays reachable, at most one click deeper).
- Cards, tinted boxes, left lines, more than one primary button per section.
