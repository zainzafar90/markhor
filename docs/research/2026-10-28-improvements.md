# Improvements and borrow list

2026-10-28, overnight. Read-only scans of T3 Code (`~/explore/t3code` @e9d6125) and Zeron (`~/explore/comet`
@4443e6b) against Zenro `main` @2cfbb34, plus the wave 6 simplify reviews. Every "missing" was grepped in
`apps/web/src` and `crates/server/src`. Nothing here is built until Zain picks it.

Effort: **S** = a day or two, **M** = about a week, **L** = weeks.

## Borrow from T3 and Zeron

Sorted by value, then effort. Dropped by decision and not counted: spaces (15), sharing beyond export (14),
GitLab and other hosts (5).

| # | Feature | From | Zenro today | Value | Effort | Port |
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
| 20 | Update Zenro servers from the UI | T3 `updateEverything.logic.ts` | agent CLIs only | med | M | the flow |
| 21 | Undo toast after archive, pin, snooze | T3 `SidebarThreadUndoNotice.tsx:11` | missing | low-med | S | pattern |
| 22 | Fork merge back, files in question answers, Cursor and Antigravity ACP presets | T3, Zeron | missing | low | S each | config / own |
| 23 | More agent MCP tools (search chats, worktree, queue control) | T3 `apps/server/src/mcp/toolkits` | 10 tools | low-med | M | tool schemas |
| 24 | Several routes per machine with failover, native phone app | T3 | one origin, web push | low-med | M-L | own design |

My pick for after the MVP fix round, in order: 1, 7, 6, 9, 8 (five S items, about a week together), then 2,
5, 4, 3 (the four high M items, about a month).

## Wave 6 simplify findings

See the simplify PRs for what was applied. Larger refactors left for later are listed in `docs/debt.md`.
