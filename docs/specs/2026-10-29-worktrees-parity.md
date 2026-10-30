# Worktrees: parity with T3, then past it

2026-10-29. Behaviour spec. Sources: T3 Code @e9d61252 (`~/explore/t3code`), Zeron (`~/explore/comet`, checked briefly), Markhor main @26716e1d. Paths are repo-relative; T3 paths start `apps/` or `packages/`. No T3 code is copied.

## Goal
A power user running 3-5 agents can start each in its own worktree from any base branch, see its state everywhere, reuse or clean up worktrees safely, and ship a PR from it. Markhor must never delete uncommitted or unpushed work, and the list must stay fast with 50 worktrees.

## Markhor today (summary)
Server is solid, UI is thin. Present: create on chat start (`crates/server/src/conversation/conversation-project.rs:70-77`), `git worktree add -b markhor/<12hex> .markhor-worktrees/<chat-id> HEAD` (`crates/server/src/worktree/worktree-add.rs:24-77`), crash-adopt (`worktree-add.rs:96`), `info/exclude` not .gitignore (`:101`), list with uncommitted/unpushed (`worktree-status.rs:33`), reconcile gone folders + report strays (`worktree-reconcile.rs:22,57`), auto-remove merged only after chat archive, never with dirty/unpushed/active run/shared (`worktree-cleanup.rs:15`, `worktree-remove.rs:105`), per-folder locks, `setup` script on create (`crates/server/src/scripts/script-start.rs:146`, `crates/contract/src/project-script.rs:5`, card `apps/web/src/scripts/setup-run-block.tsx`), PR flow (`crates/server/src/pull-request/`, `git/git-publish.rs`, `git-merge.rs`), sidebar row mark (`apps/web/src/conversations/chat-row-line.tsx:101`), Worktrees view (`apps/web/src/worktrees/worktrees-view.tsx`), "New worktree chat" (`conversations/project-heading.tsx:26`), fan-out into N worktrees (`apps/web/src/fan-out/fan-out-rules.ts`).
Gaps: base is always the checked-out HEAD (`CreateConversation` has `mode` only, `crates/contract/src/write.rs:34`); branch name fixed, not editable; folder lives inside the project; no reuse of a previous worktree; `size_bytes` is never filled (`worktree-status.rs:41`); no cleanup rules or settings; no Deck/header branch chip; no local-to-worktree switch; no base fetch.

## Behaviours

**B1 (Must). Pick the base branch when creating.** "New worktree chat" offers a base picker: current branch (default), any local branch, any remote branch, with search and a "default branch" shortcut. The worktree starts from the chosen ref, `base_branch`/`base_commit` record it, and a detached HEAD no longer blocks (pick a base instead of the error at `worktree-add.rs:39-43`).
Source: T3 `web/src/components/WorktreeBaseBranchPicker.tsx:14`, `BranchToolbarEnvModeSelector.tsx:27-46`, `web/src/components/BranchToolbar.logic.ts` (query sanitising). Markhor: none; HEAD only.

**B2 (Must). Fetch the base before branching.** When the chosen base has an upstream, `git fetch` that one ref (timeout 10 s) and branch from the remote tip; if offline or the ref is gone, fall back to the local ref and say so in the setup card. Never resolve a stale tracking ref after a failed fetch.
Source: T3 `server/src/vcs/GitVcsDriverCore.ts:4035-4087` (resolveWorktreeBaseRemote, fetchWorktreeBaseCommit, "stale tracking ref" guard). Markhor: no fetch.

**B3 (Must). Branch naming.** Default `markhor/<slug>` where slug comes from the chat title once it exists, else the 12-hex id; collisions append `-2`. Settings: prefix (default `markhor/`), mode static / from-title. Names are sanitised to valid refs (no spaces, `..`, trailing `.lock`). Renaming the branch is allowed from the header chip until a PR exists.
Source: T3 `packages/contracts/src/settings.ts:865-868` (BranchNamingMode), `web/src/components/settings/BranchNamingSettings.tsx`, `packages/shared` `sanitizeNewRefName`. Markhor: `branch_for` hex only (`worktree-add.rs:24`).

**B4 (Must). Reuse a previous worktree.** The new-chat flow lists "Previous worktree" entries for the project (clean, not merged, no open chat attached) so a new chat can continue in one. A worktree with an open chat is shown as busy, never double-attached.
Source: T3 `web/src/components/PreviousWorktreeItemContent.tsx:5`, `BranchToolbarEnvModeSelector.tsx:27,35-37` (onUsePreviousWorktree). Markhor: `dependents.rs` already counts open chats; no picker.

**B5 (Must). Where worktrees live.** Default stays `<project>/.markhor-worktrees/<id>` (works without a home dir) but add a setting "Worktrees folder" per server: an absolute path, `~` expanded, never a filesystem root, symlink-resolved before the root check; old folders stay managed after a change (keep a previous-folders list). Markhor only touches paths inside a managed folder.
Source: T3 `server/src/worktreesDirectory.ts:11-21,32-45,52-80` (resolve, previous dirs, managed-path check), `packages/contracts/src/settings.ts:1114-1116`. Markhor: fixed constant `crates/server/src/project/project-paths.rs:7`.

**B6 (Must). Setup script on create, visible and cancellable.** Keep the `setup` script. Add: live stage list (copy files, install, script) in the chat header card, open its terminal, cancel, and re-run. A failed setup never blocks the chat. Offer an env-file copy list (`.env*`, from a project setting) because a fresh worktree lacks untracked files.
Source: T3 `server/src/project/WorktreeSetupTracker.ts`, `ProjectSetupScriptRunner.ts:59` (setup vs settle trigger), `web/src/components/chat/WorktreeSetupCard.tsx:27-34`, `useWorktreeSetup.ts`, `server/src/ws.ts:2903-2905` (subscribe, cancel). Markhor: card exists (`setup-run-block.tsx`); no cancel/re-run/copy list.

**B7 (Must). Branch chip in three places.** Deck card, chat header and Details panel show one chip: branch, base, ahead/behind, dirty dot, PR number, state (active/merged/kept). Click copies the branch; the header chip also opens rename (B3) and "open folder". Local-checkout chats show the current branch with no worktree icon.
Source: T3 `web/src/components/BranchToolbar.tsx`, `sidebar/SidebarThreadRow.tsx`, `ThreadStatusIndicators.tsx`, `Sidebar.logic.ts`. Zeron `crates/ui/src/shell.rs`, `pull_requests.rs`. Markhor: sidebar mark only (`chat-row-line.tsx:101`); `pane-header-ship.tsx:31` has base only; `deck/deck-model.ts` has `branch` but the card does not render it.

**B8 (Must). Never lose work.** Removal (manual or automatic) is refused with reasons if: uncommitted, untracked or ignored files, unpushed commits, a run active, another open chat on it, a terminal open inside it, or ahead of base with no PR/merge (automatic only). Reasons are shown together. "Force remove" exists only for manual, behind a typed confirm that names the file count and commits that would be lost, and first writes a recovery ref `refs/markhor/recovered/<branch>` so commits survive. Ignored files block both normal and force removal until preserved elsewhere; Git counts and recovery refs cannot recover them.
Source: Markhor already has the first four (`worktree-remove.rs:105-120`, `worktree-cleanup.rs:15`). T3 terminal guard `server/src/storageCleanup.ts:243-253` and settle grace `:70-71`; T3 integrated check `:185-193,887-893`. Markhor lacks the terminal check and recovery ref.

**B9 (Must). Merged / stale detection.** Merged = branch is an ancestor of base, or `gh pr view` is MERGED, or PR head SHA equals the worktree head and base matches (squash merges). Stale = no commits and no file change for N days (default 14) and not merged. A worktree created less than 1 hour ago with no chat row yet is never treated as orphaned.
Source: T3 `storageCleanup.ts:185-193` (PR head/base/sha match), `:73,426` (60 min orphan grace), `:887-897`. Markhor `worktree-status.rs:46-74` (ancestor + `gh`); no stale rule, no squash-by-SHA, no grace.

**B10 (Should). Cleanup rules, per server and per project.** Settings: after merge (default on, after archive), after delete, after N days idle, settled for N days, unchanged-since-create. A "Clean up now" button shows a dry-run list (name, size, reason) before acting; the report lists removed and kept with reasons. Runs at boot and every 6 h, never while a run is active.
Source: T3 `storageCleanup.ts:85-90` (five rules), `:92-115` (per-project override), `web/src/components/settings/StorageSettings.tsx:108-186,328-370` (report UI), `packages/contracts/src/settings.test.ts:34-38`. Markhor: merged-only inside list reads (`worktree-reconcile.rs:52`); no settings.

**B11 (Should). Disk usage.** Fill `size_bytes` (du-style, hardlink-aware, capped at 5 s per folder, shown as "~") and show per-worktree and total in the Worktrees view with a sort. Offer "reclaim" for `node_modules`-style build dirs inside a clean merged worktree before removing the whole thing.
Source: T3 `storageCleanup.ts:258-283` (measureWorktree, shared-block handling), `StorageSettings.tsx:177-186`. Markhor: field exists, always null.

**B12 (Must). Switch a chat between worktree and local.** From the header chip: "Move to local checkout" (apply the worktree diff to the project when clean, else refuse with the files that conflict) and "Move to a new worktree" (stash-free: create the worktree from HEAD, carry uncommitted changes). The chat's `cwd` changes and a divider records it. Refuse while a run is active.
Source: T3 `server/src/orchestration-v2/ThreadLaunchService.ts`, `ProviderSwitchService.ts`, `ThreadManagementService.ts` (worktreePath moves with the thread). Zeron has no equivalent. Markhor: transfer between machines exists (`apps/web/src/transfer/`), not between folders.

**B13 (Must). PR from a worktree.** Header "Ship" creates the PR with base = recorded `base_branch`, not the repo default; title/body from the chat; shows checks and review state; `pr_url`/`pr_number` stored (`WorktreePublished`). After merge the chip goes "Merged" and cleanup (B9) follows.
Source: T3 `server/src/pullRequest/PullRequestService.ts`, `web/src/components/GitActionsControl.tsx`, `pullRequest/PullRequestDetailActions.tsx`. Markhor mostly has it (`git/git-pr.rs`, `git-publish.rs`, `apps/web/src/shell/pane-header-ship.tsx`); verify base wiring.

**B14 (Should). Worktree from a PR.** "Open PR in worktree" from the PR list: fetch `pull/<n>/head`, create the worktree on it, start a review chat there. Re-opening the same PR reuses its worktree (B4).
Source: T3 `web/src/components/PullRequestThreadDialog.tsx`, `chat/usePullRequestDraftThread.ts`, `server/src/pullRequest/linkedThreads.ts`, `orchestration-v2/ThreadPullRequestService.ts`. Markhor: PR list exists (`apps/web/src/pull-requests/`), no worktree entry.

**B15 (Should). Delete and merge back.** Worktrees view per row: Open chat, Open folder, Copy path, Merge into base (fast-forward or merge commit, pre-checked clean), Remove (B8). Archiving a chat offers "keep / remove worktree" (exists in `apps/web/src/archive/archive-dialog.tsx`); deleting a chat (not archive) applies the delete rule.
Source: Markhor `worktree-item.tsx`, `git/git-merge.rs`. T3 `web/src/worktreeCleanup.ts:11-30` (orphaned-on-delete: only if no other thread shares the path).

**B16 (Later). Worktree MCP/agent tools.** Let an orchestrating agent create, list and remove worktrees and start chats in them, with the same B8 guards. Source: T3 `server/src/mcp/WorktreeMcpService.ts`, `mcp/toolkits/worktree`, `toolkits/orchestrator`. Markhor has `crates/server/src/mcp/mcp-create-parts.rs:26` (create only).

**B17 (Later). Repo hooks and sparse checkout.** Honour `post-checkout`, support `core.hooksPath`, optional sparse patterns for monorepos. No T3 equivalent.

## Performance budget (medium repo: 5k files, 500 MB checkout, SSD)
| Action | Budget |
|---|---|
| Create worktree, no fetch, UI shows chat | < 2 s (git add only; setup runs after, async) |
| Create with base fetch | < 4 s, fetch capped at 10 s then fall back |
| Worktrees list, 20 worktrees, no size | < 100 ms warm, < 400 ms cold (8 parallel git reads, `GIT_PARALLEL`) |
| Size measure | background, 5 s cap per folder, cached 10 min |
| Cleanup pass, 50 worktrees | < 3 s, never blocks list, no lock wait (`Rules::Automatic` already waits 0) |
| Branch picker open | < 150 ms from cache; refs refreshed in background |
| Chip render on Deck | zero extra requests (reads the already-loaded worktree map) |

## T3 bugs and traps to avoid
- Client-sent worktree paths and branches are untrusted. Only recreate or delete paths that resolve inside a managed folder (`worktreesDirectory.ts:48-52`). Markhor: validate every id server-side, never accept a path.
- Relative path in `git worktree add` resolves against the project, not the server cwd (`worktreesDirectory.ts:70`). Always pass absolute, canonicalised paths (Markhor does, `worktree-add.rs:83`).
- A symlinked worktrees folder can point at `/`; check root after `realpath` (`worktreesDirectory.ts:26`).
- Stale remote tracking ref after a failed fetch gives a wrong base (`GitVcsDriverCore.ts:4078`).
- Worktree can exist before its chat row; a cleanup pass in that window deletes live work (`storageCleanup.ts:72-73`). Keep the 1 h grace.
- Hardlinked store files inflate size (pnpm); measure by inode (`storageCleanup.ts:258`).
- Settings synced from another OS hold foreign absolute paths; treat as invalid, not as "use default" silently (`worktreesDirectory.ts:10`).
- Sidebar state not restored after reload (`pingdotgg/t3code#24191`, noted in the layout spec); do not repeat for worktree filters.
- Markhor-specific: `git worktree prune` after any folder vanishes (done, `worktree-reconcile.rs:46`); never `rm -rf` a worktree path directly.

## Acceptance (each Must has a test)
Real-git tests in `crates/server/src/worktree/`: base from remote branch; detached HEAD with explicit base; branch collision suffix; refuse remove with untracked-only file; recovery ref written on force; squash-merge detected by PR SHA; grace window respected. Web: chip on Deck/header/Details for active, merged, kept, local; picker lists previous worktrees and disables busy ones; setup cancel.

## Adjacent T3 features Markhor lacks entirely (ranked for a 3-5 agent user)
1. **PR review guide** (AI walkthrough of a PR, grouped files, viewed-file tracking): `server/src/pullRequest/PullRequestReviewGuideService.ts`, `pullRequestViewedFiles.ts`.
2. **Orchestrator MCP** (one agent spawns and steers other chats): `server/src/mcp/toolkits/orchestrator`, `McpHttpServer.ts`.
3. **Thread settlement** (auto-detect a chat is done when its PR merges or closes, then archive and clean up): `server/src/orchestration-v2/ThreadSettlementService.ts`.
4. **Storage and cleanup settings page** (disk by category, dry-run, report): `web/src/components/settings/StorageSettings.tsx`, `server/src/storageCleanup.ts`.
5. **Send one prompt to several models** (compare side by side): `web/src/components/chat/useMultipleModelSend.ts` (Markhor fan-out covers placement, not a single-prompt compare UI; verify before building).
6. **Per-project settings overrides with inheritance badges**: `web/src/components/settings/SettingInheritance.tsx`, `ProjectDefaultsSettings.tsx`.
7. **Linked threads on a PR** (see every chat that touched a PR): `server/src/pullRequest/linkedThreads.ts`.
8. **Checkpoint restore safety** (warn before rollback overwrites dirty files): `orchestration-v2/CheckpointRestoreSafety.ts`. Markhor has rewind; check for the dirty-file guard.
9. **Known workspaces scanner** (find existing agent sessions on disk to import): `server/src/project/AgentSessionScanner.ts`, `workspace/KnownWorkspaces.ts`.
10. **Project actions with settle trigger** (script runs when a chat settles): `web/src/components/settings/ProjectActionsSettings.tsx`, `ProjectSetupScriptRunner.ts:59`.

Zeron note: its UI crates list worktree and change-request views (`comet/crates/ui/src/change_requests.rs`, `pull_requests.rs`, `pickers.rs`) but no server-side cleanup or base picker was found in a brief check; T3 is the bar.

## Worktree wire compatibility and owner policy

Clients opt into the worktree extensions with `X-Markhor-Worktrees: 1` on HTTP and
SSE requests. Without that exact capability, lists omit `size_approx` and report
partial sizes as unknown; removal, archive and cleanup map `terminal_open` and
`shared` to the existing `run_active` reason. Legacy SSE skips
`conversation.folder_changed` while advancing its internal journal cursor;
subsequent supported events retain their original sequence numbers. History
continues using the existing notice block kind. Capability clients receive the
folder-change event and render the timeline divider.

Any paired device may read worktree settings and env-copy lists (shown read-only);
changing them (POST) requires an owner, as do removal,
force removal, cleanup (including dry runs), branch rename and both move routes.
Archive requires an owner when `remove_worktree` is requested. Force removal
requires `confirmation` matching the exact branch name, in addition to matching
uncommitted-file and unpushed-commit counts; missing or different confirmation
returns `confirm_required` before filesystem changes.

## Worktree list snapshots

List requests read stored worktree records and cached Git counts. A cold or expired
status reports null counts while a background refresh runs; it never invents clean
counts. Completed counts remain fresh for two seconds. Filesystem changes become
visible after that window and the next successful refresh. Git failures remain
unknown. Eight shared admission slots bound status Git reads, and two slots bound
background size walks. The cache retains at most 256 worktree snapshots. Destructive guards always read fresh Git and activity state
under the folder lock; they never use display snapshots.

Listing does not prune, mark merged or remove folders. Startup and a thirty-second
maintenance loop perform reconciliation and cleanup; explicit cleanup runs the same
operation. The ignored medium-repo benchmark measures the first pending response as
cold, waits for actual counts, then measures the warm cached response.
