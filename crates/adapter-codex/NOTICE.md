# Notices

Parts of this crate are adapted from deesign's `crates/harness/src/codex/`, which is carried
from Zeron (MIT License, Copyright (c) 2026 Wing). The code was rewritten, not copied verbatim:

- `src/codex-wire.rs` and `src/codex-session.rs`: the app-server request shapes for `initialize`,
  `initialized`, `thread/start`, `thread/resume`, `turn/start` and `turn/interrupt`, and the
  `result.thread.id` / `result.turn.id` response fields (from `mod.rs`).
- `src/codex-ending.rs`: the `turn/completed` status and `turn.error.message` mapping (from
  `turn_outcome.rs` and `normalize.rs`).
- `src/codex-approval.rs`: the `item/commandExecution/requestApproval` and
  `item/fileChange/requestApproval` method names, the `{"decision":"accept"}` and
  `{"decision":"decline"}` replies, the `item/tool/requestUserInput` method name and the
  `-32601` reply for unsupported server requests (from `control_requests.rs`).
- `src/codex-normalize.rs` and `src/codex-items.rs`: the delta, item and `thread/tokenUsage/updated` field
  names, and the fallback text for agent messages that never streamed (from `normalize.rs`,
  `mod.rs` and the recorded `tests/fixtures/codex/live-0.146.1-multi-agent.jsonl`).
- `tests/fixtures/fake-codex.sh`: the idea of a scripted fake app-server and its `rid` id
  extraction (from `tests/fixtures/fake-codex.sh`).
- `tests/fixtures/t3/*.jsonl`: inbound frames trimmed from T3 Code (MIT) recorded Codex transcripts
  under `apps/server/src/orchestration-v2/testkit/fixtures/` (`turn_interrupt`,
  `thread_fork_native_prior_turn`, `provider_thread_resume`), used by `tests/codex/t3-wire.rs`.

Ported from T3 Code (MIT License, Copyright (c) 2026 T3 Tools Inc.):

- `src/codex-wire.rs`: `initialize` always sends `experimentalApi: true`
  (from `apps/server/src/provider/CodexProvider.ts`).
- `src/codex-rpc-error.rs`: the JSON-RPC error `code` is kept and a missing thread counts only as `-32600` with
  Codex's own wording (from `apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts`).
- `src/turn-list.rs`: the `thread/turns/list` request (`sortDirection: desc`, `itemsView: summary`) and the
  recorded page shape in its tests (from `apps/server/src/provider/CodexThreadRevert.ts` and the `thread_rollback`
  fixture). `thread/revert` was not ported: it drops turns in place, and Markhor rewinds by forking.
- `src/normalize-summary.rs`: reasoning parts keyed by item, stream and index, so distinct parts get a break
  (from `apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts`, `appendReasoning`).
- `src/session-title.rs`: the newest nonempty `thread_name` per thread from `$CODEX_HOME/session_index.jsonl` (last
  megabyte only), and the leading setup blocks skipped when a title comes from the first prompt (from
  `apps/server/src/project/AgentSessionScanner.ts`, `parseCodexThreadNames` and `CODEX_TITLE_PREAMBLE`).
- `src/thread-config.rs`: the thread config passed on `thread/start`, `thread/resume` and `thread/fork`: `mcp_servers.<name>`
  with `tool_timeout_sec` and `http_headers.Authorization`, and `shell_environment_policy.set.<VAR>` for the origin
  marker (from `apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts`, `codexThreadRuntimeParams`).
- `tests/fixtures/t3/thread-start-config.json`: the recorded `thread/start` config shape, trimmed of T3's extra
  tool keys, used by `src/thread-config-tests.rs` (from `apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.test.ts`).
- `tests/fixtures/t3/oauth-login.jsonl`: the `mcpServer/oauth/login`, `account/login/start` and completed-notification
  shapes, trimmed from T3 Code `packages/effect-codex-app-server/src/_generated/schema.gen.ts`, used by
  `src/mcp-login-tests.rs`. Still unproven against a live agent.
- `src/mcp-elicitation.rs` and its tests: `mcpServer/elicitation/request` answered as an approval: the once-option
  pick, boolean persistence fields set false, defaults, a decline when a required field cannot be filled or the
  mode is `url`. Session and always grants were not ported (from `apps/server/src/provider/CodexMcpElicitation.ts`).
- `tests/fixtures/t3/mcp-elicitation.json`: the form request from `apps/server/src/provider/CodexMcpElicitation.test.ts`.
- `src/items-collab.rs` and its tests: the `collabAgentToolCall` and `subAgentActivity` item shapes (from
  `packages/effect-codex-app-server/src/_generated/schema.gen.ts` and the `subagent` and `subagent_v2` transcripts).

deesign's auto-resume fallback (a fresh `thread/start` after a failed `thread/resume`) was
deliberately not carried over.

- `src/session-scan.rs`: the 32 KB prefix read that finds each rollout's recorded folder, subagents skipped (from T3 Code `apps/server/src/project/AgentSessionScanner.ts`).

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
