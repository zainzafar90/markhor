# Wave 4: PR workspace (list, detail, checks, files, threads)

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. The write side (comment, review, resolve, ready, re-run, hand-offs) is in [pr-review](2026-10-26-wave-4-pr-review.md).

Depends on: wave 3 [git actions](2026-10-25-wave-3-git-actions.md) (ship bar, PR chip, Merge split button, folder lock, gh runner, error classes). This spec does not respec them. It reuses the wave 3 [turn diffs](2026-10-25-wave-3-turn-diffs.md) renderer and caps.

## Goal
Read a GitHub PR inside Markhor, on desktop and phone: what it is, whether checks pass, what changed, and what reviewers said. You get there from the chat's PR chip or from a per-project PR list, without opening github.com. Everything is read through the `gh` CLI that is already signed in on the host that runs the chat.

## Behaviours

B1 (Must). The PR chip in the ship bar opens the PR pane for that chat's PR. On wide screens it is a right-pane tab beside Session and Diff. On a phone it is a full-screen sheet. The pane is bound to the PR number and head SHA it showed, never to "the branch's PR".
Source: Markhor chip links out to the PR URL (`apps/web/src/git/ship-actions.ts:148-166`). Zeron opens PRs as tabs in a chat's right pane (`comet/crates/ui/src/shell/chat_pull_requests.rs`) and caps a PR pane at 8 tabs (`comet/crates/ui/src/shell/pull_request_pane.rs:15`). Wave 3 review P1 1: Merge picked the recorded branch's PR, not the shown one (`docs/research/2026-10-26-message-row-git-review-codex.md:5-8`).

B2 (Must). A PR list per project, as a main view (`view=prs&env=&project=`), like the worktrees and usage views. It shows open PRs in three groups: Needs you (review requested from you, or yours with failing checks or changes requested), Yours, Others. Each row: title, number, author, branch → base, draft, checks, review decision, +/−, updated. 50 per page with "Load more". A filter box matches title, branch and author locally.
Source: T3 groups Authored / Review requested / Others (`t3code/apps/web/src/components/pullRequest/pullRequestList.logic.ts:65-69,278-299`), with 7 sorts and many filters (`pullRequestListOptions.ts:19-39`; `PullRequestListFilters.tsx:138-154`). Zeron shows open PRs only, 50 per page (`comet/crates/engine/src/source_control.rs:36,943`), grouped by attention (`comet/crates/ui/src/pull_requests.rs:131-169`). Markhor view routing: `apps/web/src/shell/use-main-view.ts:3-36`.

B3 (Must). Detail header: title, number, author, state (open, draft, merged, closed), branch → base, short head SHA, review decision, mergeable (clean, conflicting, unknown), +/− and file count, updated time. Unknown values say "unknown", never a guess.
Source: Zeron never infers readiness from missing data and lists it as "Missing information" (`comet/crates/proto/src/change_request_assessment.rs:239-262`). Zeron's detail fields (`source_control.rs:584-600`). Markhor's `PrSummary` has only number, url, state, checks (`crates/contract/src/git-status.rs:30-36`).

B4 (Must). Overview tab: the PR body rendered with Markhor's reply renderer (no raw HTML, remote images click-to-load, see [rich replies](2026-10-26-wave-4-rich-replies.md) B6). Below it, the conversation in time order: top-level comments, reviews with their verdict, and review threads (path:line, resolved, outdated, reply count). Bot comments fold into one "N bot comments" row. Resolved threads fold.
Source: T3 hides bots and resolved threads with persisted filters (`t3code/apps/web/src/components/pullRequest/PullRequestSummaryTab.tsx:372-376`) and groups threads in its timeline (`PullRequestTimelineTab.tsx:627`). Zeron shows threads read-only in Activity (`comet/crates/ui/src/pull_request_detail.rs:1272-1283`) and strips `script`, `style`, `iframe` from bodies (`comet/crates/ui/src/pull_request_media.rs:28-35`).

B5 (Must). Checks tab: every check with name, state (failing, pending, passing, skipped, cancelled), required or not, duration and a Details link. Failing first, then pending, then the rest. The summary matches the ship bar's rule: failing beats pending beats passing. Checks are read for the shown head SHA only. If the host's head moved, the checks are marked stale and re-read.
Source: T3 groups needs-attention, running, completed (`t3code/apps/web/src/components/pullRequest/PullRequestChecksPopover.tsx:55-125`) and has 7 states with an optional `required` (`t3code/packages/contracts/src/pullRequest.ts:95-103`). Zeron drops checks rather than attest them when its metadata head differs (`comet/crates/engine/src/source_control.rs:632-652`). Markhor's mapping is at `crates/server/src/git/git-pr-read.rs:12-27,80-112`.

B6 (Must). Files tab: the PR's diff against its base, as read from the host (not the local working tree). The file list comes first. Each file's patch loads when opened. It uses Markhor's existing diff renderer and caps: 256 KiB per file, 2 MiB total, 500 files (`crates/contract/src/git.rs:5-8`). Past a cap, the file says "Too large to show here" with a github.com link.
Source: same shape as wave 3 decision 9 for turn diffs (`docs/specs/2026-10-25-wave-3-specs.md`, Decisions). T3 caps the diff at 8 MiB with a 60 s timeout and falls back to the paged files API past 300 files (`t3code/packages/source-control-github/src/server/GitHubPullRequestApi.ts:346-347,2054-2088`). Zeron turns a big PR into a whole-detail decode error at its 1 MiB cap (`comet/crates/engine/src/source_control.rs:33,603-605`).

B7 (Must). Review threads also show inline in the Files tab, at their line, on the side they were written. An outdated thread shows at the top of its file with "outdated". Inline display is read-only here; replying is [pr-review](2026-10-26-wave-4-pr-review.md) B3.
Source: T3 annotations with Resolve, outdated tag and reply count (`t3code/apps/web/src/components/pullRequest/PullRequestReviewAnnotation.tsx:110-256`); thread contract with path, line, side, `isOutdated` (`t3code/packages/contracts/src/pullRequest.ts:176-189`). Zeron does not place threads on lines (Activity only).

B8 (Must). Freshness. The server caches each read with a short life: list 30 s, detail 60 s, checks 15 s while any are pending. Two devices asking at once share one `gh` call. The pane re-reads checks every 30 s only while it is visible and a check is pending, else every 2 min. A hidden pane makes no calls. A Refresh button forces a read.
Source: T3 TTLs list 30 s, detail 60 s, checks 15 s (`t3code/apps/server/src/pullRequest/PullRequestService.ts:117-145`) and polls checks every 45 or 60 s (`t3code/packages/client-runtime/src/pullRequestChecks.ts:23-29`). Zeron shares in-flight reads (`comet/crates/engine/src/source_control.rs:367-432`). Markhor has no server PR cache; each client refresh runs `git fetch` plus `gh pr view` (`crates/server/src/git/git-refresh.rs:27-30`; `apps/web/src/git/use-git-status.ts:11,31-38`).

B9 (Must). Failures read per section. A failed thread read leaves the header, checks and files on screen with "Review threads couldn't load: <class>". Classes: `gh_missing`, `gh_logged_out` (names the machine), `gh_rate_limited` (with the reset time), `pr_not_found`, `gh_unreachable`, `gh_timeout`. Raw `gh` stderr never forms the text.
Source: Zeron swallows the thread error with `.ok()` (`comet/crates/engine/src/source_control.rs:655`) and a rate limit blocks all PR reads, even Refresh, for 15 min (`:388-393`). Markhor's `PrUnavailable` has three reasons (`crates/contract/src/git-status.rs:40-44`). Wave 3 classes: [git actions](2026-10-25-wave-3-git-actions.md) B6.

B10 (Should). The PR list row and detail show a "Needs you" reason in plain words: "Checks failing", "Changes requested", "Review requested", "Conflicts with base", "Ready to merge". Ready means open, not draft, checks passing, mergeable clean, and review approved or not required. Any unknown input means not ready.
Source: Zeron `Facts::assess()` (`comet/crates/proto/src/change_request_assessment.rs:239-285`). T3 sorts by "ready" and "blocked" (`pullRequestListOptions.ts:19-39`).

B11 (Should). "Open in a worktree chat" on a PR you don't have locally. It makes a worktree chat on the PR's head branch in that project, using the existing worktree flow. Fork PRs check out the fork's branch read-only for push ("Push goes to the fork; you may not have access").
Source: T3 offers Local or Worktree for a PR reference (`t3code/apps/web/src/components/PullRequestThreadDialog.tsx:62-317`). Zeron hands off with `gh pr checkout` (`comet/crates/ui/src/pull_request_handoff.rs:157-177`).

B12 (Later). Files-viewed marks, synced with github.com. Commit-by-commit scope. Stacked PRs. GitHub Enterprise hosts. Board-wide search across projects. Watching a PR and waking the agent on a failed check (needs wave 5 scheduled tasks and the agent MCP server; T3 does this in `t3code/apps/server/src/orchestration-v2/PullRequestWatchReactor.ts:40-45`).

## Markhor today
- PR data: `PrSummary {number, url, state, checks}` and `PrUnavailable` (`crates/contract/src/git-status.rs:12-36`). Worktrees store only `pr_url`, `pr_number` (`crates/server/src/worktree/worktree-row.rs:13,140-148`).
- `gh` calls: `auth status`, `repo create`, `pr create`, `pr view <branch> --json number,url,state,isDraft,statusCheckRollup`, `pr merge`, `repo view` merge options (`crates/server/src/git/git-gh.rs:25-68`; `git-pr-read.rs:11,31`; `git-merge.rs:74`; `git-merge-method.rs:19,110`).
- Runner: no shell, `GH_PROMPT_DISABLED=1`, `LC_ALL=C`, 10 s read step, group kill, stderr redacted (`crates/server/src/git/git-command.rs:11-14,61-79`). Stdout is fully buffered with no cap (`:110-123`).
- Routes: `git/status`, `git/refresh`, `git/pr`, `git/merge`, `git/merge-options` (`crates/server/src/http/git-routes.rs:80-97`). Nothing lists PRs, reads a body, threads, checks or the PR diff.
- Web: ship bar and PR chip (`apps/web/src/git/ship-bar.tsx`, `ship-actions.ts:148-166`). Right pane kinds are `panel` and `diff` (`apps/web/src/shell/panel-memory.ts:3`).

## Edge cases
- Phone: the pane is a full-screen sheet with tabs as a segmented row. Inline threads collapse to a marker you tap. Long file paths truncate from the start.
- Offline client: the last read shows with its age. Refresh is disabled.
- Two devices: they share the server cache (B8). One device's Refresh updates both through a `pr.updated` journal event.
- VPS vs Mac: `gh` login is per host. The PR list for a project on the Mac reads through the Mac's `gh`. "Logged out" names the machine.
- Crash: nothing durable is written by reads. The cache is memory only and empty after boot.
- Large PRs: 300+ files, 2,000-comment threads, 100+ checks. Lists are capped and say "showing 100 of 412" with a github.com link, never a silent cut (T3 caps silently at 10 pages, `GitHubPullRequestApi.ts:371-373`).
- Fork PRs and same-named branches: the chat's PR is found by number once known, not by branch name (Markhor today looks up by branch, `git-pr-read.rs:31`).
- Head moves while open: header shows "New commits since you opened this" with Reload. Checks and files never mix two heads.
- Agents: none. Reads never start an agent turn.

## Performance budget (S29)
| What | Target | How measured |
| --- | --- | --- |
| PR list, cache warm | p95 ≤ 100 ms server | S29 with the fake `gh` (`crates/server/tests/support/fake-gh.sh`) |
| PR list, cold, fake `gh` with 300 ms latency | ≤ 1 s to first rows | S29 |
| Detail header and checks painted after click, warm | p95 ≤ 200 ms | S29 browser, frame-aligned like S7 |
| File list for 300 files | p95 ≤ 150 ms render; first patch ≤ 300 ms | S29, as S22 |
| `gh` calls with the pane hidden for 10 min | 0 | S29 trace |
| `gh` calls with the pane open 10 min, checks passing | ≤ 6 | S29 trace |
| Server RSS for 20 cached PRs | +≤ 16 MiB | S29 RSS sample |

## Their bugs to avoid
- Zeron's 15-minute global rate-limit cooldown blocks even Refresh (`source_control.rs:388-393`). Lesson: honour the reset time the host gives.
- Zeron's 1 MiB cap fails the whole detail (`source_control.rs:603-605`). Lesson: cap each section, degrade per section (B9).
- Zeron runs 3+ sequential `gh` calls with no overall deadline (`source_control.rs:584-655`). Lesson: one 15 s deadline per detail read; sections run in parallel.
- T3's silent caps on threads, labels and checks (`GitHubPullRequestApi.ts:371-373,1998,2168`). Lesson: say what was cut.
- Markhor's own `url.contains("github.com")` host check (`crates/server/src/git/git-pr.rs:33-38`). Lesson: parse the remote URL's host exactly.

## Left out on purpose
T3's 23,500-line PR folder: 7 sorts, label and author filters, Guide tab, stacks, speed actions (Shift-click, drag-close), reactions, reviewer and label pickers, the disk read cache and the background sync reactor. Zeron's stars and personal views. Multi-forge. These serve people who review many PRs a day; Zain ships a few.

## Hard constraints
- `gh` CLI only. Markhor never reads or stores a GitHub token (AGENTS.md: never read credentials). T3 reads one with `gh auth token` (`t3code/packages/source-control-github/src/server/GitHubCredentials.ts:136-150`); we don't.
- Every `gh` read has a stdout cap (proposal 4 MiB) and redacts before it truncates (wave 3 review P1 2).
- Contract additions (PR list, detail, checks, threads, files, `pr.updated`, new error classes) go through the integrator.
- Files under 200 lines, named `pull-request-*` (server) and `pr-*` (web).

## Acceptance checklist
- [ ] The PR chip opens the pane bound to the shown number and head (B1).
- [ ] The list groups Needs you / Yours / Others and pages at 50 (B2).
- [ ] Unknown header fields read "unknown" (B3).
- [ ] Bot comments and resolved threads fold (B4).
- [ ] Checks are for the shown head; a moved head marks them stale (B5).
- [ ] A 600-file PR shows 500 files and the cut, with no error (B6).
- [ ] Threads sit on their lines; outdated ones are labelled (B7).
- [ ] Two devices share one `gh` call; a hidden pane makes none (B8, S29).
- [ ] A failing thread read leaves checks and files visible (B9).
- [ ] The S29 gates pass.

## Not verified
- The exact `gh pr view --json` and `gh api graphql` fields for threads, `isOutdated`, `required` checks and `mergeable` on every `gh` version. T3 and Zeron use GraphQL for these; the field list was read from their code, not run.
- `gh` rate-limit output text and whether a reset time can be read without spending quota (`gh api rate_limit` is believed free).
- All S29 targets are proposals.
