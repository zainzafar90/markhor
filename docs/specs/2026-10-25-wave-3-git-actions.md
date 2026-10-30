# Wave 3: Git actions from a chat

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7. Background: idea 3
"Ship bar" in [ux ideas](../research/2026-10-25-ux-ideas-from-usage.md) (about 1 in 12 messages asks to commit, push,
merge or open a PR).

## Goal
Ship from the chat without typing "commit and push". You see the chat folder's git state at a glance, and you can Commit, Push, Open PR, Merge and switch or create a branch, one click each. The chat folder is the agent's worktree when it has one, otherwise the project folder.

## Behaviours

B1 (Must). A ship bar in the changes card and the session panel shows:
- branch → base
- uncommitted files
- unpushed commits
- ahead and behind upstream
- the PR number, its state (open, draft, merged, closed) and a checks summary (passing, failing, pending)

The data comes from a new light read with no diff bodies. "Behind" needs a fetch. Fetch runs when the bar opens and then every 5 min while it is visible, with a 10 s timeout and no prompts. The bar never waits for the fetch to paint.
Source: T3 status model (`t3code/packages/contracts/src/git.ts:217-252`), caches with a 1 s status TTL and 60 s PR lookups (`t3code/apps/server/src/git/GitManager.ts:166-186`), and prompt-off env (`t3code/apps/server/src/vcs/GitVcsDriverCore.ts:104-110`). Markhor has no ahead/behind, fetch or checks (not found). The only PR read is `gh pr view --json url,number,state` (`crates/server/src/git/git-publish-steps.rs:135-154`).

B2 (Must). Actions are Commit, Push and Open PR, plus the existing combined "Commit, push & create PR". Each runs the same idempotent steps Publish uses today, exposed on their own. Running a step that is already done reports "nothing to do", not an error.
Source: T3 action enum commit / push / create_pr / commit_push / commit_push_pr (`t3code/packages/contracts/src/git.ts:18-24`). Markhor steps `commit_all`, `push`, `existing_pr`, `open_pr` (`git-publish-steps.rs:35-172`). Publish "converges, so a retry is always safe" (`apps/web/src/git/use-publish.ts:15`).

B3 (Must). Commit opens a small box with the message. The default is today's template: the chat title, a blank line, then one `- path` per file (`git-publish-steps.rs:61-69`). A file checklist lets you leave files out. The PR body is the commit message body, or the file list. It is never empty.
Source: today the PR body is empty when the template was used (`crates/server/src/git/git-publish.rs:78`, `message.unwrap_or_default()`). T3 lets you deselect files (`t3code/apps/web/src/components/GitActionsControl.tsx:1097`).

B4 (Must). Locks:
- A git write action is refused while a run is active in this chat, or in any chat sharing the folder.
- While a git action runs, the chat's queue does not dispatch. A send waits and goes when the action ends.

This closes today's race, where `RunActive` is checked once and a run can start mid-publish (`git-publish.rs:40-45`). T3 has no such guard (not found in GitManager).

B5 (Must). Progress is journaled per phase (branch, commit, push, PR), so every device sees "Pushing…". A failure shows a fixed sentence plus the last 40 lines of hook or git output (stdout and stderr, credentials redacted).
Source: T3 streams phase and hook events with lines capped at 500 chars (`git.ts:436-493`; `GitManager.ts:163,509-518`). Markhor drops stdout on failure (`crates/server/src/git/git-command.rs:141-147`) and shows only "Publishing…" (`apps/web/src/git/changes-card.tsx:26-93`).

B6 (Must). New error classes with fixed copy:
- `git_auth_failed`: push or fetch was refused for credentials.
- `hook_failed`: a commit or push hook exited non-zero.
- `git_identity_missing`: no `user.name` or `user.email`.
- `detached_head`.
- `behind_upstream`: "pull or rebase first".

The raw stderr never forms the class text.
Source: T3 reasons and their regex table, "stderr can echo credentials" (`git.ts:350-365`; `GitVcsDriverCore.ts:433-472`). Markhor maps push auth to generic `git_failed` (`git-command.rs:48-58`). The redaction it does have is at `crates/server/src/git/git-redact.rs:2-22`.

B7 (Must). Branch, for chats in the project folder: the bar shows the current branch. "New branch" creates a branch and switches to it. "Switch branch" picks from local branches (search, at most 200). Git's own refusal on a dirty tree is shown, never forced. Publish no longer switches the user's folder to a `markhor/…` branch silently. It asks: "Publish will switch <folder> from main to markhor/ab12. Continue?"
Source: today Publish checks out the chat branch in the project folder (`git-publish.rs:56`; `git-publish-steps.rs:18-32`). T3 `switchRef` ends with `--` so a stale ref can't become a path checkout (`GitVcsDriverCore.ts:4269-4358`, `:4340`).

B8 (Must). Worktree chats keep their fixed branch `markhor/<id>` (`crates/server/src/worktree/worktree-add.rs:21-25`). There is no switch. (Should) Rename the branch from the chat title.
Source: Zeron renames worktree branches from the title (`comet/crates/engine/src/repos.rs:1591-1628`).

B9 (Must). Merge:
- When the PR is open, "Merge PR" runs the host merge through `gh pr merge` with the repo's default method. If checks are failing or pending, it asks first.
- After the merge, the worktree is marked Merged with the existing state change (`crates/server/src/worktree/worktree-cleanup.rs:38-48`).
- (Should) For worktree chats with no remote, "Merge into base" runs a local merge in the project folder, but only when that folder is on the base branch and clean. Otherwise it says why.

Source: T3 merges only on the host (`t3code/apps/web/src/components/pullRequest/usePullRequestActions.ts:146-175`). There is no local merge (not found).

B10 (Must). Committing or pushing on the default branch asks first, and offers "Make a branch and do it there".
Source: T3 default-branch dialog (`t3code/apps/web/src/components/GitActionsControl.logic.ts:329-367`).

B11 (Must). Push goes to the branch's upstream remote, or to the only remote. It no longer assumes `origin` (`git-publish-steps.rs:118`). With no remote, the button keeps today's "Publish to GitHub" path (`apps/web/src/git/publish-copy.ts:4-6`).

B12 (Should). "Fix checks" and "Address review" stage a prepared prompt in the composer (PR number, failing check names, branch). The user sends it. It costs no turn until sent.
Source: Zeron PR hand-offs open the prompt unsent and harden untrusted text (`comet/crates/ui/src/pull_request_handoff.rs:9-14,112-155`).

B13 (Later):
- AI-written commit and PR text.
- A feed of the agent's own git commands (idea 10).
- Pull and rebase buttons.
- Multi-forge (GitLab and others), and a PR review page.

## Markhor today
- The only write path is Publish, `POST /v1/conversations/{id}/publish` (`crates/server/src/http/http-router.rs:96`; `crates/server/src/git/git-publish.rs:30-119`): validate, RunActive check, repo checks, ensure branch, `add -A` + commit, then ahead check, optional `gh repo create`, `push --porcelain -u origin`, PR view or create, and record.
- Runner: Git and Gh tools, no shell, prompts off, 120 s publish step, group kill on timeout reading "outcome unknown" (`git-command.rs:11-13,42-43,61-78`).
- Errors: `crates/contract/src/reply.rs:17-77`. Web copy: `apps/web/src/errors/workspace-error-copy.ts:10-41`.
- Worktree removal is safe: no `--force`, `branch -d`, and keep reasons listed (`crates/server/src/worktree/worktree-remove.rs:25-143`). Keep it.

## Edge cases
- Two devices press Commit together: the lock (B4) runs one. The other gets "nothing to commit" or waits, never two commits.
- Offline client: the bar shows the last state with its age. Actions are disabled.
- VPS vs Mac: `gh` login is per machine. "Logged out" names the machine: "gh is not logged in on vps". A Mac asleep reads offline (existing).
- Crash or timeout mid-push: `git_timeout` reads "outcome unknown, safe to retry" (`reply.rs`; `use-publish.ts:48`). The next status read shows the truth.
- Slow hooks: they get the 120 s step. Signing with a pinentry prompt would hang, so when `commit.gpgsign` is on and no agent is reachable, Markhor says so up front.
- Large repos: the status read uses `status --porcelain=v2 --branch` once. No diff bodies.
- Detached HEAD, no commits yet and submodule changes are each named in the bar. LFS pushes count against the step timeout.
- The agent commits by itself during a turn: the bar refreshes when the run ends.

## Performance budget (S23)
| What | Target | How measured |
| --- | --- | --- |
| Status read without fetch, 10k-file repo | p95 ≤ 150 ms server | S23 against the S19 repo |
| With fetch (background) | ≤ 2 s; bar painted before it | S23 with a local bare remote |
| Click to first progress event painted | p95 ≤ 200 ms | S23 |
| Idle with the bar hidden | 0 git calls, 0 timers | S6 trace |

## Their bugs to avoid
- Markhor's own `existing_pr` treats any gh failure (network, auth) as "no PR" and then tries to create one (`git-publish-steps.rs:139-141`). Lesson: classify the failure first.
- Zeron deletes worktrees with `--force` and `branch -D`, which loses unpushed work (`comet/crates/engine/src/repos.rs:1633-1665`). Markhor's removal is already safer.
- Zeron's git helper has no timeout and no prompt-off env (`repos.rs:276-300`). Markhor's runner already has both.
- T3's 2,077-line GitActionsControl infers one "quick action" from many states (`GitActionsControl.logic.ts:177-327`). Lesson: show the buttons that apply, with reasons, not a guessed default.

## Left out on purpose
T3's AI commit, branch and PR text with style policies (`GitManager.ts:800-849,2056-2105`), the 70-file PR page, stacked PRs, multi-forge providers and PR caches with backoff. Zeron's 4,475-line source_control engine. These are big for one person shipping a few chats a day.

## Hard constraints
- Never `--force` push, never `--no-verify`, never `reset --hard`, and never delete a branch without the existing keep rules.
- Contract changes (git status reply, action commands and events, new error codes) go through the integrator.
- Any change to auth (gh tokens, credential helpers) needs Zain's OK (AGENTS.md).

## Acceptance checklist
- [ ] The bar shows branch, uncommitted, unpushed, ahead/behind, PR state and checks (B1).
- [ ] Commit, Push and Open PR each work alone and say "nothing to do" when done (B2).
- [ ] The PR body is never empty (B3).
- [ ] A send during a push waits; a push during a run is refused (B4).
- [ ] A failing pre-commit hook shows `hook_failed` and its output (B5, B6).
- [ ] An auth failure reads `git_auth_failed` with no token in the text (B6).
- [ ] Switch and new branch work; Publish asks before switching the folder (B7).
- [ ] Merge PR runs and marks the worktree Merged (B9).
- [ ] The default-branch confirm appears (B10). A non-origin remote pushes (B11).
- [ ] The S23 gates pass.

## Not verified
- `gh pr merge` behaviour with branch protection and merge queues. The checks fields needed (`statusCheckRollup`) from `gh pr view --json`.
- Fetch cost on a slow VPS link. All S23 targets are proposals.
