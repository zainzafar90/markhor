# Improvements and borrow list

2026-10-28, overnight. Read-only scans of T3 Code (`~/explore/t3code` @e9d6125) and Zeron (`~/explore/comet`
@4443e6b) against Markhor `main` @2cfbb34, plus the wave 6 simplify reviews. Every "missing" was grepped in
`apps/web/src` and `crates/server/src`. Nothing here is built until Zain picks it.

Effort: **S** = a day or two, **M** = about a week, **L** = weeks.

## Next features (Zain, 2026-10-28)

**Parked (Zain, 2026-10-28): too much for now.** T3-style worktrees (estimated 6-8 days of work, 2-3 calendar days with two builders; full T3 inventory in the conversation summary: base branch picker, start from origin, worktree-by-default, reuse, branch prefix, setup wait/settle scripts, one worktrees folder, idle-day and no-commit cleanup with "Clean up now", one-click move into a worktree):

1. Auto-cleanup of worktrees for idle chats and chats whose PR merged (keep Markhor's safety checks; T3 once deleted dirty worktrees, #23866). T3 `apps/server/src/storageCleanup.ts:118`.
2. Merge a worktree chat back into its source chat/branch. T3 `t3_thread_merge_back`, `ThreadRelationshipsControl.tsx:626`.
3. One-click move a chat into a worktree or back (handoff). T3 `t3_worktree_handoff`.
4. Choose the base branch or start from the remote when creating a worktree chat. T3 `workspaceStrategy` (`baseRef`, `startFromOrigin`).

Then: the native iOS app (Zeron route, SwiftUI, iOS only, focused phone scope), pending Zain's go.

## Borrow from T3 and Zeron

Sorted by value, then effort. Dropped by decision and not counted: spaces (15), sharing beyond export (14),
GitLab and other hosts (5).

| # | Feature | From | Markhor today | Value | Effort | Port |
|---|---|---|---|---|---|---|
| 1 | "Always allow this session" on approvals, deny with a typed reason | T3 `components/chat/ComposerPendingApprovalActions.tsx:28` | allow / deny only | high (fewer phone taps) | S | own design |
| 2 | Plan card in the chat: "Plan ready", Implement / refine | T3 `components/chat/ProposedPlanCard.tsx:41`, `proposedPlan.ts` | Plan toggle only | high | M | UI reference; adapters emit a plan block |
| 3 | AI-written commit message, PR title and body, branch name | T3 `apps/server/src/textGeneration/ClaudeTextGeneration.ts` | fixed template | high | M | prompts and output schemas |
| 4 | Git history: paged commits, lane graph, search | Zeron `engine/src/repos.rs:826`, `ui/src/history.rs` | missing | high | M | paging and lane logic from `repos.rs` |
| 5 | File tree create, rename, move, delete (behind the file edit switch) | Zeron `engine/src/workspace_files/mutations.rs:10,83` | open, copy path, edit only | high | M | `mutations.rs` (path-jailed, no-replace) |
| 6 | Discard changes, per file or all | Zeron `ui/src/changes.rs:1703` | missing | med | S | own design behind a confirm |
| 7 | Notification sounds: done, needs you, error | Zeron `ui/src/sound.rs:45` | voice tones only | med | S | own design |
| 8 | Auto-archive idle chats and chats whose PR merged | T3 `orchestration-v2/ThreadSettlementService.ts` | manual | med | S | the rules |
| 9 | Diff options: split or unified, wrap, ignore whitespace | T3 `components/DiffPanel.tsx:899` | none | med | S | own design |
| 10 | Fast mode next to effort | T3 `components/chat/TraitsSpeed.tsx:8` | missing | med | S | own design |
| 11 | Cost estimate on the usage page | T3 `apps/server/src/usage/usagePricing.ts` | tokens only | med (low on flat plans) | S | rate table |
| 12 | Worktree folder per device | Zeron `engine/src/worktree_settings.rs:20` | fixed folder | low-med | S | small file |
| 13 | PR badge on sidebar rows, watch PR wakes the agent on CI or review | T3 `orchestration-v2/PullRequestWatchReactor.ts:173` | PR in git status only | med | M | own design |
| 14 | Named sidebar sections, drag between them, manual order | Zeron `ui/src/shell/sidebar_sections.rs`; T3 `Sidebar.drag.ts` | pins and snooze | med | M | own design |
| 15 | Side chat pane and a sub-agent lanes card | Zeron `ui/src/shell/side_chats.rs:36`, `session_lanes.rs` | fork, nested children | med | M | own design |
| 16 | Images in tool chips, Codex generated images | Zeron `ui/src/tool_images.rs` | markdown and file view only | med | M | own design |
| 17 | AI chat titles, regenerate title | Zeron `engine/src/titles.rs:33`; T3 `ThreadTitleRegenerationService.ts` | first 60 chars | med | M | retry ladder |
| 18 | Agent CLI auto-update policy and "update available" banner | Zeron `engine/src/harness_updates.rs` | manual update panel | med | M | own design |
| 19 | Context chips: terminal selection, another chat, drag a file to mention | T3 `TerminalContextInlineChip.tsx`, `fileTreeDragMention.ts` | `@file` only | med | M | `fileTreeDragMention.ts` |
| 20 | Update Markhor servers from the UI | T3 `updateEverything.logic.ts` | agent CLIs only | med | M | the flow |
| 21 | Undo toast after archive, pin, snooze | T3 `SidebarThreadUndoNotice.tsx:11` | missing | low-med | S | pattern |
| 22 | Fork merge back, files in question answers, Cursor and Antigravity ACP presets | T3, Zeron | missing | low | S each | config / own |
| 23 | More agent MCP tools (search chats, worktree, queue control) | T3 `apps/server/src/mcp/toolkits` | 10 tools | low-med | M | tool schemas |
| 24 | Several routes per machine with failover, native phone app | T3 | one origin, web push | low-med | M-L | own design |

My pick for after the MVP fix round, in order: 1, 7, 6, 9, 8 (five S items, about a week together), then 2,
5, 4, 3 (the four high M items, about a month).

## Speed

Gates exist for every wave 4-6 budget except S56 (spaces, dropped). Findings from reading code, not profiling.

| Finding | Where | Value | Effort |
|---|---|---|---|
| Every new block re-sorts all loaded blocks (O(n log n) per tool call); add a push fast path when the ordinal is past the last | `web/transcript/transcript-blocks.ts:101`, `transcript-block-order.ts:19` | high | S |
| WebKit gate covers only S3, S4, S6; the iPhone budgets of waves 4-6 (e.g. S32 keypress ≤33 ms) never run on WebKit | `tools/bench/src/bench-gates-webkit.ts:44` | med | M |
| Journal append serialises each event twice and runs MAX(seq), an UPDATE and a strftime SELECT per delta | `srv/journal/journal-append.rs:133`, `run/run-record.rs:104` | med | M |
| Each SSE client does its own SQLite read per head change; read once and broadcast | `srv/http/event-stream.rs:148` | med | L |
| `text = text || chunk` rewrites the whole block per delta (quadratic on long replies) | `srv/history/block-write.rs:80` | low | M |

## Code health

No file is over 200 lines; about 80 sit at 190-200.

| Finding | Where | Value | Effort |
|---|---|---|---|
| Process-group code copied in 4 adapters plus ACP (`group.rs`, `signal_warning` verbatim twice); one shared crate | `crates/adapter-*/src/group.rs` | high | M |
| `resolve_binary` / `is_executable` and `on_interrupt_signal` copied across adapters | `crates/adapter-*/src/launch.rs:21` | med | S |
| No tests of their own: web `app/`, `connection/`, `settings/device-storage.ts`; server `journal/`, `notes/`, `timeline/` | | med | M |
| `formatBytes` three times, `formatElapsed` twice | `web/attachments/attachment-limits.ts:13` and others | low | S |

## Rough spots in the app

| Finding | Where | Value | Effort |
|---|---|---|---|
| Raw error text ("Failed to fetch") in wave 4-6 views; route them through `errors/workspace-error-copy.ts` | `web/schedule/schedule-run-history.tsx:24`, `handoff/handoff-brief-view.tsx:49`, `terminal/terminal-pane.tsx:33`, `transcript/transcript-view.tsx:52` | high | M |
| Script Run and Stop have no pending state; a double tap starts two runs | `web/scripts/scripts-card.tsx:29` | med | S |
| Wave 4-6 styles (PR, diff, ship bar, agents, accounts, share, preview, file tree) have no phone rules or 44 px tap targets | `web/styles/*.css` | med | M |
| Fixed-column grids with no narrow rule; empty onboarding agent list renders a bare list | `web/styles/diff.css:126`, `onboarding/onboarding-agents.tsx:64` | low | S |

## My picks for the first week after the MVP

1. Raw errors to plain copy, script button pending state, block push fast path (S/M, high value, no new features).
2. Borrow list 1, 7, 6, 9, 8: always-allow approvals, notification sounds, discard changes, diff options, auto-archive.
3. One shared adapter process crate (removes the most duplicated code).
