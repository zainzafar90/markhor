**NO-GO for deployment.** Reviewed both requested first-parent diffs against their specs. File references use `c5ba211`; only documentation changed after `a45439c`. No files changed.

Findings are ranked most severe first.

1. **P1 — Merge can merge a different PR from the one displayed.**  
   [git-merge.rs:74](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-merge.rs:74), [git-branch.rs:120](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-branch.rs:120).  
   **Scenario:** Publish records branch A. Switch that in-folder chat to B. Status displays B’s PR, but Merge selects the recorded branch A and merges A’s PR. Passing checks mean no confirmation appears.  
   **Fix:** Resolve the current branch for in-folder chats, bind the request to the displayed PR/head, and mark a worktree merged only when its branch matches the merged PR.

2. **P1 — Truncating stdout before redaction can expose credentials in error detail.**  
   [git-failure.rs:72](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-failure.rs:72), [git-command.rs:120](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-command.rs:120).  
   **Scenario:** A failing pre-push hook prints a long credential-bearing URL. If `@host` falls beyond character 500, truncation removes the delimiter needed to recognize the credentials. Non-GitHub passwords survive into HTTP `detail`. Pre-push hooks can write directly to stdout. [Git implementation](https://github.com/git/git/blob/v2.50.1/transport.c#L1243-L1260).  
   **Fix:** Redact complete stdout and stderr before truncating lines. Add a regression with the URL authority crossing the cutoff.

3. **P1 — The folder lock does not consistently identify the worktree being modified.**  
   [git-chat.rs:53](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-chat.rs:53), [git-chat.rs:71](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-chat.rs:71), [folder-run-active.rs:11](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/folder-run-active.rs:11).  
   **Scenario:** `/repo` and `/repo/src` are valid separate project paths but share HEAD/index; their different lock keys permit checkout during another chat’s run. Separately, a removed-worktree chat locks its obsolete cwd while its new Git actions fall back to modifying the project folder.  
   **Fix:** Use one canonical Git worktree identity throughout admission and active-run checks. Reject removed-worktree targets instead of silently falling back.

4. **P1 — Native background work bypasses the active-run guard.**  
   [folder-run-active.rs:11](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/folder-run-active.rs:11), [turn-finish.rs:58](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/turn-finish.rs:58).  
   **Scenario:** Claude reports foreground completion while native background tasks remain alive. The database no longer contains a dispatching/running command, so Commit or checkout proceeds while those tasks can still modify files. This exposure existed in Publish and remains in the new standalone actions.  
   **Fix:** Include native background ownership in the same folder-admission mechanism, including autonomous wakeups. A one-time busy check is insufficient.

5. **P1 — The merge is not pinned to the head whose checks were inspected.**  
   [git-pr-read.rs:11](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-pr-read.rs:11), [git-merge.rs:52](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-merge.rs:52).  
   **Scenario:** Zenro reads passing checks for commit A. Another device pushes B before the merge executes. On a repository where those checks are not required, B can merge without the failing/pending-check confirmation.  
   **Fix:** Read `headRefOid` alongside checks and pass `--match-head-commit`; reject changed heads and reassess checks. [GitHub CLI option](https://cli.github.com/manual/gh_pr_merge).

6. **P2 — “Commit 500 files” can commit additional, unseen files.**  
   [commit-box.tsx:19](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/commit-box.tsx:19), [git-commit.rs:91](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-commit.rs:91).  
   **Scenario:** Status lists its first 500 changes. Checking every displayed file sends `files: null`, which means `git add -A`; an undisplayed 501st file is committed too. Files created after opening the checklist also sneak in.  
   **Fix:** Submit explicit checked paths for checklist commits.

7. **P2 — “Make a branch and do it there” corrupts the base used by later Publish.**  
   [git-branch-guard.rs:52](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-branch-guard.rs:52), [git-publish-record.rs:22](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-publish-record.rs:22).  
   **Scenario:** Commit creates `zenro/<id>` without recording its original base. Later Publish records that branch as both head and base. Its ahead calculation is permanently zero, returning “nothing to publish”; subsequent Open PR also inherits the wrong base.  
   **Fix:** Record the original branch/base before checkout. Extend the branch-off regression through Publish and Open PR.

8. **P2 — Queue admission is recorded as a completed merge.**  
   [git-merge.rs:60](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-merge.rs:60).  
   **Scenario:** `gh pr merge` succeeds by enabling auto-merge or adding the PR to a merge queue. Zenro immediately persists `Merged`, although the PR remains open and could subsequently fail. This is documented CLI behavior. [GitHub CLI manual](https://cli.github.com/manual/gh_pr_merge).  
   **Fix:** Re-read host state after the operation. Keep queued/auto-merge-pending distinct; record `Merged` only after the host reports it.

9. **P2 — Merge completion can resurrect a removed worktree.**  
   [git-merge.rs:84](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-merge.rs:84), [worktree-row.rs:161](/Users/zainzafar/projects/fun/zenro/crates/server/src/worktree/worktree-row.rs:161).  
   **Scenario:** A clean, pushed worktree is removed while `gh pr merge` waits. Completion uses its captured Active record and changes the current Removed state back to Merged. Removal does not participate in the folder lock.  
   **Fix:** Perform a transactional Active→Merged transition against current state, and coordinate removal with Git actions.

10. **P2 — Bookmarks cannot update normally in a history window.**  
    [transcript-store.ts:183](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-store.ts:183), [use-bookmark-toggle.ts:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-bookmark-toggle.ts:41).  
    **Scenario:** Jump to an unloaded older message and bookmark it. The server saves it, but history windows discard bookmark events and the toggle ignores its successful reply. The button stays unmarked; repeated clicks keep sending `true`. Another device viewing history also stays stale.  
    **Fix:** Apply bookmark events to loaded history blocks, including events buffered during loading.

11. **P2 — Pagination can permanently discard a concurrent bookmark event.**  
    [transcript-fold-bookmark.ts:9](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-fold-bookmark.ts:9), [transcript-store.ts:146](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-store.ts:146).  
    **Scenario:** An older-page request snapshots sequence 5. Bookmark event 6 arrives before its block is loaded, gets discarded, and advances the cursor. The older response then inserts an unmarked block; event 6 never replays.  
    **Fix:** Retain mutations received during pagination and replay those newer than the returned page.

12. **P2 — Initial-query invalidation can lose bookmark synchronization indefinitely.**  
    [use-timeline-turns.ts:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-timeline-turns.ts:36), [use-chat-bookmarks.ts:24](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-chat-bookmarks.ts:24).  
    **Scenario:** A bookmark event invalidates an initial request already in flight. TanStack reuses that request; its older response clears invalidation. With infinite freshness, the strip or palette remains stale indefinitely.  
    **Fix:** Fence responses against intervening events and schedule a post-flight refresh, or explicitly cancel and replace the initial request.

13. **P2 — Branch changes can retain another branch’s PR and checks.**  
    [env-invalidation.ts:51](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/env-invalidation.ts:51), [use-git-status.ts:51](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/use-git-status.ts:51).  
    **Scenario:** Another device switches A→B. Events refresh local status but omit `git-refresh`; its cached A PR overrides B’s local data for up to five minutes. The branch label and Merge action can therefore describe different targets.  
    **Fix:** Invalidate host refresh after completed Git changes and reject refreshed data belonging to another branch. Bind mutation requests to displayed identities.

14. **P2 — Successful fetches do not update displayed ahead/behind counts.**  
    [use-git-status.ts:49](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/use-git-status.ts:49).  
    **Scenario:** The remote advances. Refresh fetches and returns updated counts, but `mergeStatus` copies only PR/fetch fields. The bar continues showing pre-fetch counts and can leave Push enabled.  
    **Fix:** Apply the newer post-fetch status, with branch/freshness checks, or refresh the local query after fetch.

15. **P2 — Every bookmark click refetches and rebuilds the entire timeline summary.**  
    [env-invalidation.ts:64](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/env-invalidation.ts:64), [timeline-turns.rs:54](/Users/zainzafar/projects/fun/zenro/crates/server/src/timeline/timeline-turns.rs:54).  
    **Scenario:** One mark requires a write/event round trip followed by `/turns`, which scans every user turn and regroups it. Work grows with chat length despite only one bookmark changing. Existing debt records 47–929 ms against the 100 ms target; I did not rerun that measurement.  
    **Fix:** Update cached bookmark/group counts from mutation/event data, retaining refetch for reconciliation. Avoid unrelated conversation-list invalidation.

16. **P2 — A merged PR prevents opening a subsequent PR on the same branch.**  
    [git-pr.rs:75](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-pr.rs:75), [ship-actions.ts:72](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/ship-actions.ts:72).  
    **Scenario:** Continue an in-folder feature branch after its PR merges. The UI still counts the merged PR as open and hides Open PR; the server likewise returns the old merged PR as “nothing to do.”  
    **Fix:** Only Open/Draft PRs satisfy “already open.” Permit creation after either Closed or Merged.

17. **P2 — Reply Markdown copy is missing.**  
    [block-row.tsx:54](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/block-row.tsx:54), [message-action-row.tsx:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/message-action-row.tsx:41).  
    **Scenario:** User messages get Copy, but assistant replies render only their Markdown content. B3’s reply-copy behavior is unavailable; manual selection copies rendered content instead of Markdown source.  
    **Fix:** Add Copy to finished replies using authored source text. Zeron already preserves that source explicitly in [transcript.rs:1285](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:1285).

18. **P2 — S21’s render gate can conceal a per-token regression.**  
    [page-row.ts:23](/Users/zainzafar/projects/fun/zenro/tools/bench/src/page-row.ts:23), [scenario-find-stream.ts:90](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-find-stream.ts:90).  
    **Scenario:** The observer counts all transcript text mutations as time-label changes, including assistant streaming. Subtracting those from action-row renders lets one unwanted row render per token score zero.  
    **Fix:** Count text changes only inside action-row `<time>` elements. Verify the gate fails when an intentional per-token row render is introduced.

19. **P3 — The lightweight ship bar depends on a successful full diff.**  
    [session-panel.tsx:37](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/session-panel.tsx:37), [changes-card.tsx:49](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/changes-card.tsx:49).  
    **Scenario:** A slow or failed diff delays or removes otherwise usable Git status/actions. An unborn repository never reaches the implemented “No commits yet” bar state because diff rejects missing HEAD first.  
    **Fix:** Load and render status independently; confine diff failures to the diff portion.

20. **P3 — Already-open controls bypass offline disabling.**  
    [ship-bar.tsx:125](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/ship-bar.tsx:125), [branch-menu.tsx:65](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/branch-menu.tsx:65).  
    **Scenario:** Open Commit, Branch, or a confirmation, then lose the event connection while HTTP remains reachable. Main triggers disable, but the existing form/choices still send writes.  
    **Fix:** Propagate connectivity to secondary controls and guard the shared invocation.

21. **P3 — Relative times ignore server/device clock skew.**  
    [use-message-time.ts:8](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-message-time.ts:8), [message-time.ts:19](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/message-time.ts:19).  
    **Scenario:** A device ten minutes ahead immediately displays a newly accepted message as “10 min.” A device behind can retain “just now” for the skew duration.  
    **Fix:** Capture the server `Date` offset once and use the corrected clock, as specified.

Reference comparison used T3 `e9d61252` and Zeron `4443e6b` read-only. T3 explicitly distinguishes merge-queue/auto-merge behavior in [GitHubPullRequestApi.ts:2569](/Users/zainzafar/explore/t3code/packages/source-control-github/src/server/GitHubPullRequestApi.ts:2569), but its normal merge path also lacks an expected-head guard—copying it would retain that race. Its selectable merge-method policy is ahead of Zenro’s fixed allowed-method ordering. Zeron’s bookmarks are [device-local PR stars](/Users/zainzafar/explore/comet/crates/ui/src/settings.rs:1223), so they provide no message-sync precedent. Retry/Edit/Fork remain later lanes according to the repository’s wave index.

Verification: **37 focused web tests passed**. Additional in-memory probes reproduced both transcript bookmark failures, the initial-query race, mixed-branch status, capped selection, and the defective render counter. The credential cutoff was reproduced with synthetic data.

I found no new action-row subscription to assistant tokens, leaked UI timer, synchronous Git subprocess on the reviewed async paths, or bookmark journal-rebuild loss. Normal Publish asks before switching the project branch. Rust integration tests, builds, browser S21/S23 gates, and live GitHub operations were not run.

**Confidence: 95%** in the findings; concurrency and host-operation findings remain source-verified rather than live-reproduced.

🟢 Review complete; no files changed.
