# Approvals, permission modes and plan card

Piece 1 of 4 from the 2026-11-07 chat-polish request (then fast file/browser panes, Claude-style right panel,
timeline fold). Zain: "permissions mode and all its not very intuitive", "look at how T3 renders chat".

## Why

Today an approval is a card with the tool name, a box of free text and Deny/Allow. You cannot tell at a glance
what kind of thing the agent wants (run a command? edit a file?), you cannot say "stop asking for this", and the
answered card stays full size forever. The permission mode lives inside the "…" menu, so most people never see
which mode they are in. Plan mode has no plan card: Claude's ExitPlanMode shows up as a plain tool row.

## What T3 does (checked in ~/explore/t3code, HEAD d5fc29fe5)

- Approval row replaces the tool row inline; icon + label per kind: terminal/Command, square-pen/File change,
  eye/File to read, wrench/Permission (`apps/web/src/components/chat/TimelinePendingApprovalRow.tsx:15-32`).
  Detail in selectable mono text capped at `max-h-40` (`:56-65`). Amber "Waiting for approval" line (`:77-80`).
- Buttons: Decline and Approve shown, "Always allow this session" and Cancel in a More menu
  (`ComposerPendingApprovalActions.tsx:26-47`). No keyboard shortcuts.
- Claude "allow for session" = allow with `updatedPermissions` set to the request's `permission_suggestions`
  (`apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.testkit.ts:1083-1091`). Codex/OpenCode use
  `acceptForSession`; ACP picks the `allow_always` option.
- After answering, the row collapses to one line; the decision itself is not shown (we do better: we show it).
- Modes: Supervised / Auto-accept edits / Auto / Full access with lock / pen-line / sparkles / shield-off icons
  (`runtimeModeConfig.ts:8-33`). A chip in the composer footer opens a segmented icon menu with a hover
  description; `mod+shift+a` (`ComposerFooterControls.tsx:99-246`, `packages/shared/src/keybindings.ts:119`).
  Build/Plan toggle button next to it (`:55-97`).
- Plan card: rounded card, "Plan" badge, title, Copy/Download menu, 10-line preview with Expand over 20 lines
  (`ProposedPlanCard.tsx:77-231`). "Implement" primary action after a plan (`ComposerPrimaryActions.tsx:211-264`).

## What we build

### Approval card (web, inline in the transcript, where it is today)

- Head: kind icon + kind label + short target. Kinds from the tool name using the existing classifier in
  `apps/web/src/transcript/tool/tool-summary.ts`: Command (terminal icon), File change (pen), File read (eye),
  Web (globe), Plan (see plan card), Other (wrench, shows the tool name).
- Body: the summary as selectable mono text, still capped at 12 lines with "Show all N lines".
- State line: amber "Waiting for you" while pending (no left accent line, no tinted card background:
  Zain's screen bar forbids left lines; the amber goes on the small status text and icon only).
- Buttons, right-aligned, in this order: Deny, "Allow for session" (only when the request says it can be
  remembered), Allow (primary). Keys while an approval is pending and focus is not in a text field:
  `1` Allow, `2` Allow for session (when offered), `3` Deny. Each button shows its key as a small kbd hint.
  Mirrors Claude Code's own CLI numbering.
- After answering: the card collapses to a single row: kind icon, target, and the outcome in muted text
  ("Allowed", "Allowed for session", "Denied", "Expired"). Clicking the row opens the summary again.
- The floating "Approval needed ↓" chip, retries and 409 handling stay as they are.

### Allow for session (contract + server + adapters)

- `Decision` gains `allow_session`; `ApprovalStatus` gains `allowed_session`.
- `AdapterEvent::ApprovalRequested` and the `Approval` block gain `can_allow_session: bool`
  (serde default `false` so old journals and blocks still read).
- Each adapter says whether it can remember, and maps the decision natively:
  - Claude: offered when the control request carries non-empty `permission_suggestions`; answer = allow line
    with `updatedPermissions` = those suggestions. Otherwise not offered.
  - Codex: offered for command and file-change approvals; answer with the app-server's session-scoped accept
    (`acceptForSession` / `approved_for_session`, whichever the protocol version we speak uses: read our
    codex wire code and T3's Codex adapter to confirm).
  - ACP: not offered (Sol review: `allow_always` scope is agent-defined, may outlive the session).
  - OpenCode: not offered (Sol review: `always` saves project-wide approvals).
  - Pi, Cursor, fake: not offered. If `allow_session` arrives anyway it is treated as a plain allow and
    the status recorded is `allowed`, never `allowed_session` (no lying about what is remembered).
- When `can_allow_session` is false the server downgrades `allow_session` to `allow` (status `allowed`) and
  logs at debug. No error: keeps races and old clients simple.

### Permission mode chip (web composer bar)

- Always visible on desktop in the composer bar, left of the model picker: icon + short label
  ("Ask", "Accept edits", "Auto", "Full access"). Phone width: icon only.
- Icons: Ask = lock, Accept edits = pen, Auto = sparkles, Full access = shield-off. Full access label uses
  the warning colour only on the icon.
- Click opens the existing control menu listing only the modes the harness supports (from
  `apps/web/src/controls/agent-controls.ts`), each row: icon, label, the existing one-line hint, a check on
  the current one. Default mode marked "(default)".
- Plan toggle: a separate small button next to the chip (icon: ruler-pen / "Plan" label when on), visible
  only when the harness supports plan. On = filled accent background.
- Shortcuts: `⌘⇧A` opens the mode menu (arrow keys + Enter pick). Plan toggles with the button and a `/plan`
  slash command (add it if missing). No plan key: the obvious ones clash with browser shortcuts.
- The "Permissions: X" and "Plan mode" items in the "…" menu are removed (one place for each control).

### Plan card (Claude ExitPlanMode)

- A tool block named `ExitPlanMode` (input `{ "plan": "<markdown>" }`) renders as a plan card instead of a
  tool row: "Plan" badge, markdown body (existing `MarkdownText`), 10-line preview with Expand when longer
  than 20 lines, Copy button.
- When an approval for `ExitPlanMode` is pending, the approval does not render its own card; the plan card
  shows the actions instead: "Keep planning" (deny) and "Implement" (allow, primary). Keys `1` Implement,
  `3` Keep planning. Answering also flips the chat's plan setting off on Implement (if the adapter does not
  already; `drive-fence.rs` says the CLI may switch it itself, the builder confirms which).
- No pending approval (e.g. full access): the card shows "Implement" which turns plan off and sends
  "Implement the plan." as the next message.

## Non-goals (this piece)

- Typed feedback that declines and redirects (T3's composer trick). Deny, then type. Logged as debt.
- Codex proposed-plan cards (Codex plan mode output is not normalised yet). Logged as debt.
- Mobile apps (iOS/Android) rendering of the new statuses beyond not crashing: they must still decode
  `allowed_session` (show as "Allowed") and ignore `can_allow_session`. Builder checks mobile-core decoding.
- Structured tool fields on the contract (piece 4 decides that).

## Anti-goals

- Left accent lines, tinted card backgrounds, chatty copy. Labels are plain and short.
- Ever recording "allowed for session" when the agent was not actually told to remember.

## Budgets

- No new dependencies. Approval card renders in under 2 ms (it is small; just don't parse JSON per render
  without memo).
- Every file under 200 lines, per ENGINEERING.md.
