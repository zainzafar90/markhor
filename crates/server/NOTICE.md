# Notices

Parts of this crate are ported from T3 Code (Copyright (c) 2026 T3 Tools Inc., MIT License). The code was
rewritten, not copied verbatim.

- `src/antigravity/antigravity-pin.rs`, `src/antigravity/antigravity-install.rs`: the Antigravity release
  layout, an entry (`agy_acp_server.par`) beside its `localharness_external` harness, and an install that
  refuses an archive missing either (from `apps/server/src/provider/antigravityRelease.ts` and
  `AntigravityInstallation.ts`). The other Antigravity sign-in methods (`oauth-business`, `gemini-api-key`,
  `agent-platform`) are not ported.
- `src/antigravity/antigravity-callback.rs`, `src/antigravity/antigravity-service.rs`: a remote sign-in. The
  person pastes the redirect URL from their browser, it is checked against the pending sign-in, and one GET
  goes to the agent's loopback listener with a 10 second limit (from `apps/server/src/provider/antigravityCallback.ts`
  and `AntigravityAuth.ts`). The check itself lives in `crates/adapter-acp` (see its `NOTICE.md`).
- `src/terminal/terminal-sign-in.rs`: an ACP agent's terminal sign-in runs the agent binary with its own
  arguments plus the method's `args`, and the method's `env`, in a terminal tied to no chat (from
  `packages/provider-acp-registry/src/server/auth.ts`, `runTerminal`). The environment is the agent's
  allowlist plus the method's variables, not the whole server environment; the sign-in check after the
  command ends is the agent's next session, not a separate check.
- `src/terminal/terminal-viewer-sizes.rs`, `src/terminal/terminal-session-size.rs`: sizing the shared PTY to the
  smallest attached viewer, one viewer per client, with an unattached caller unable to resize (from
  `apps/server/src/terminal/Manager.ts` `sharedViewerGrid` and `resizeLocked`). The viewer key is the device, not
  a connection id.
- `src/todo/todo-parse.rs`: the trimmed `explanation` that rides with a Codex plan update (from
  `apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts`, the `turn/plan/updated` handler).
- `src/agent-cli/agent-cli-update-plan.rs` and its tests: which install a Codex update may touch. A standalone install
  (a path with `/packages/standalone/`) runs `codex update` with `CODEX_HOME` set to the folder that holds it. An npm
  global (`/lib/node_modules/@openai/codex/`), bun or yarn install gets its package manager's command, and any other
  install is left to the user (from `apps/server/src/provider/Drivers/CodexDriver.ts` and
  `packages/provider-core/src/server/maintenanceResolver.ts`). pnpm, Volta, mise and Homebrew installs are not ported.
- `src/transfer/transfer-source-read.rs`: a move refuses a chat over 10,000 blocks instead of cutting it (from
  `apps/server/src/orchestration-v2/http.ts`, `thread_transcript_too_large`).
- `src/worktree/move/worktree-move-submodules.rs`: a worktree with submodules is not moved or removed. It is one
  when its admin folder has `modules`, or an index gitlink has a `.git` (from `apps/server/src/vcs/worktreeRemoval.ts`).
  LFS is not handled.
- `src/checkpoint/checkpoint-git-capped.rs`: turn-diff name and count lists stop at 16 MiB, with
  `diff.relative=false` (from `apps/server/src/vcs/GitVcsDriverCore.ts`).
- `src/worktree/cleanup/worktree-held.rs`: idle cleanup skips a worktree held for usage-limit recovery (from
  `apps/server/src/storageCleanup.ts`, `heldForLimitRecovery`). Held here means an enabled resume task for the chat.
- `src/chat-group/chat-group-create.rs`, `src/mcp/mcp-create-parts.rs`: a worktree branch named locally from the chat's first message (from `ThreadLaunchService.ts`, minus the model call).
- `src/git/git-gh-host.rs`: GitHub Enterprise hosts (`*.ghe.com`, GH_HOST) and `isRequired` asked only on github.com (from `GitHubCredentials.ts` and `GitHubPullRequestApi.ts`).
- `src/pull-request/pull-request-chat.rs`: opening a pull request in its own worktree from `refs/pull/<n>/head` (from `GitManager.ts` `preparePullRequestThread`). A free worktree already linked to the pull request is reused. The head branch's own name and upstream config are kept only when the base remote's branch is at the pull request head; otherwise `markhor/pr-<n>/<name>` is used with no upstream (T3 adds a fork remote; not ported). Setup scripts never run on reuse.
- `src/pull-request/pull-request-chat-advance.rs`, `pull-request-chat-place.rs`: a clean reused checkout fast-forwards to the head, or resets after a rewrite only if it still sits on the previously fetched head, keeping the old commit at `refs/markhor/pre-refresh` (from `GitVcsDriverCore.ts` `refreshCheckedOutBranch` and `GitManager.ts` `resolvePullRequestWorktreeLocalBranchName`).

- `src/import/import-candidates.rs`: the folder candidates list merged across agents, deduped by real folder, with a `truncated` flag (from T3 Code `apps/server/src/project/AgentSessionScanner.ts`).
- `src/agent-cli/agent-cli-latest.rs`, `agent-cli-latest-fetch.rs`: the latest-version lookup with a one hour found and one minute missing cache, shared in-flight lookups, and the npm registry reply (from `packages/provider-core/src/server/ProviderLatestVersions.ts` and `maintenanceResolver.ts`).
- `src/agent-cli/agent-cli-update-brew.rs`, `agent-cli-update-plan.rs`: Homebrew keg ownership from the real path and the pnpm global update command (from `maintenanceResolver.ts`).

MIT License text: Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal in the Software
without restriction, including without limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to
whom the Software is furnished to do so, subject to the following conditions: The above
copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR
A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
IN THE SOFTWARE.

- `src/pull-request/pull-request-repo-marked.rs`: a remote carrying gh's `remote.<name>.gh-resolved` mark (`base` or
  `owner/name`) is the pull request repo, ahead of origin; two marks are refused (from
  `packages/source-control-github/src/server/gitHubRepositoryResolution.ts`, `selectGitHubBaseRepository`). The
  upstream/github/origin ranking is not ported.
- `src/checkpoint/checkpoint-snapshot-reseed.rs`: a checkpoint index rebuilt from HEAD in a cone sparse checkout is
  read with `index.sparse=true` so out-of-cone files stay flagged and are not saved as deletions, and a non-cone
  sparse checkout refuses the rebuild (from `apps/server/src/vcs/GitVcsDriver.ts`, the checkpoint index setup). The
  racy-timestamp restore and the flagged-entry rescan are not ported.
- `src/timeline/timeline-turn-cache.rs`: the cache sums retained bytes and drops past a cap, as `apps/server/src/orchestration-v2/LiveStreamBudget.ts` does (ours drops the least recently opened list, not the stream; the size memo is not ported).
- `src/handoff/handoff-rewind.rs`: a turn's agent comes from the last kept run that started, and its model from that run's `run.started`, not the queued receipt (from `packages/client-runtime/src/handoff.ts`, `resolvePendingHandoff`). The provider-group check is not ported.
- `src/handoff/handoff-run-session.rs`: a turn's session comes from its own run's `run.started` event, not the newest session of that agent, for the rewind cut and the fork source (from `packages/provider-opencode/src/v2/adapter.ts`, the session lookup per run). The back-to switch still reads the agent's newest session.
- `src/pull-request/pull-request-write-remark.rs`: reacting to and rewriting a comment, the issue comment and the review comment each by their own call (from `packages/source-control-github/src/server/pullRequestMutations.graphql.ts`, `AddReaction`, `UpdateIssueComment`, `UpdateReviewComment`). Ours calls the REST endpoints with the comment's database id, so no node id is read; removing a reaction is not ported.
- `src/pull-request/pull-request-write-auto-merge.rs`: turning auto-merge on or off (from the same file, `EnablePullRequestAutoMerge`, `DisablePullRequestAutoMerge`). Ours runs `gh pr merge --auto` pinned to the head and the repo's allowed method; the merge-queue rule is left to the host.
- `src/git/git-merge-setting.rs`: a merge method names the project's pick before the last used, only while the repo allows it (from `apps/web/src/components/pullRequest/pullRequestDetail.logic.ts`, `resolvePullRequestMergeMethod`). Ours keeps the pick on the server per project, not in client settings; the legacy per-project override map is not ported.
- `src/pull-request/pull-request-write-reaction.rs`, `src/pull-request/pull-request-reactions.rs`: adding and removing a reaction on the body, a comment or a review by the host node id, and the reaction counts with the viewer's own state (from `packages/source-control-github/src/server/pullRequestMutations.graphql.ts`, `AddReaction` and `RemoveReaction`, and `gitHubPullRequestJson.ts`, `toReactions`). Ours looks the node id up with one `gh api` read per write; reactor names are not ported.
- `src/project/project-defaults.rs`: a project's default agent and account start its new chats unless the request picks otherwise (from T3 Code `packages/contracts/src/project.ts`, `defaultModelSelection`), Copyright (c) 2026 T3 Tools Inc., MIT License. Ours checks the agent and account on save and skips a removed account at chat creation.
- `src/pull-request/pull-request-write-host.rs`, `src/pull-request/pull-request-write-approve.rs`: update branch, delete branch, revert and approve workflow runs on a pull request (from T3 Code `packages/source-control-github/src/server/GitHubPullRequestApi.ts` and `pullRequestMutations.graphql.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/pull-request/pull-request-gitlab.rs`, `src/pull-request/pull-request-gitlab-read.rs`: GitLab merge requests read through `glab` (from T3 Code `packages/source-control-gitlab/src/shared/definition.ts` and `src/server/gitLabMergeRequestJson.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License. Ours is read-only.
- `src/pull-request/pull-request-gitlab-sections.rs`, `pull-request-gitlab-talk.rs`, `pull-request-gitlab-files.rs`: GitLab merge request pipeline jobs, discussions and diffs read through `glab api` (endpoints, the 30-per-page diff limit and reply shapes from T3 Code `packages/source-control-gitlab/src/server/GitLabPullRequestCli.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License. Ours is read-only and reads no approvals.
- `src/tailnet/`: the Tailscale status `https` capability check and the `serve` on and off arguments (from T3 Code `packages/tailscale/src/tailscale.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/secrets/`: the `op read` call shape and its headless cache flag (from T3 Code `packages/secret-provider-onepassword/src/server/driver.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/access/proof-verify.rs`: the signed request proof fields and checks (from T3 Code `packages/shared/src/dpop.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
