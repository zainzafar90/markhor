# Notices

Parts of this crate are ported from T3 Code (Copyright (c) 2026 T3 Tools Inc., MIT License). The code was
rewritten, not copied verbatim.

- `src/agent-home.rs`: expanding `~` in `CODEX_HOME` and `CLAUDE_CONFIG_DIR`, skipping an unresolved value and
  setting the variable at spawn (from `packages/provider-core/src/server/instanceEnvironment.ts`
  `mergeProviderInstanceEnvironment` and `pathExpansion.ts`).
- `src/session-folder-key.rs`: keying a project folder by `dev:ino` from one stat, falling back to its real path
  (from `apps/server/src/project/AgentSessionScanner.ts` `directoryIdentity` and the project merge).
- `src/pull-request-chat.rs`: the open-in-worktree request for a pull request (from `GitManager.ts` `preparePullRequestThread`).

- `src/subagent-update.rs`: the sub-agent status words and fields (from `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`).
- `src/session-scan.rs`: the scan result shapes and folder grouping behind Import N projects (from `apps/server/src/project/AgentSessionScanner.ts` and `packages/contracts/src/agentSessions.ts`, `AgentSessionProjectCandidate`).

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
- `src/project.rs` (`default_acp_agent`, `default_account_id`, `absent_or_null`): a per-project default chat agent and account, absent for unchanged and null for cleared on update (from T3 Code `packages/contracts/src/project.ts`, `defaultModelSelection`), Copyright (c) 2026 T3 Tools Inc., MIT License. Ours stores an ACP agent id and an account id, not a model selection.
