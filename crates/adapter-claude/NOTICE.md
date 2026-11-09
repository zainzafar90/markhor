# Notices

Parts of this crate are adapted from deesign's `crates/harness/src/claude/`, which is carried
from Zeron (MIT License, Copyright (c) 2026 Wing). The code was rewritten, not copied verbatim:

- `src/claude-wire.rs`: the stream-json frame shapes, the user message line and the interrupt
  control request line (from `wire.rs` and `wire_messages.rs`).
- `src/claude-failure.rs`: the assistant error code wording, the result subtype fallbacks and the
  `[ede_diagnostic]` filter (from `normalize.rs`).
- `src/claude-launch.rs`: the list of nested Claude environment markers to remove (from
  `process/owned.rs`).
- `tests/fixtures/frames/*.jsonl`: small hand-written frames modelled on deesign's recorded
  Claude CLI 2.1.228 capture (`tests/fixtures/claude/live-2.1.228-background-subagent.jsonl`).
- `tests/fixtures/fake-claude.sh`: the idea of a scripted fake CLI (from `tests/fixtures/fake-claude.sh`).
- `tests/fixtures/t3/*.jsonl`: inbound frames trimmed from T3 Code (MIT) recorded Claude transcripts
  under `apps/server/src/orchestration-v2/testkit/fixtures/` (`claude_background_task_after_root`,
  `simple`, `thread_fork_native_fork_local_rollback`), used by `tests/claude/t3-wire.rs`.

Parts are ported from T3 Code (MIT License, Copyright (c) 2026 T3 Tools Inc.), rewritten in Rust:

- `src/task-store.rs`, `src/task-list-fill.rs`: reading Claude's own task files for a to-do list
  (from `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`, `readClaudeTaskList`).
- `src/claude-launch.rs`: the full host session marker list (from `apps/server/src/provider/Drivers/ClaudeHome.ts`).
- `src/skill-dispatch.rs`: moving text before a mid-message skill into its own block (from
  `apps/server/src/provider/Drivers/ClaudeSkillDispatch.ts`).
- `src/mcp-config.rs`: the HTTP tool entry's `timeout` field (from
  `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`, `claudeMcpQueryOverrides`).
- `src/configured-model.rs`, `src/claude-launch.rs`: requesting summarized thinking unless settings turn
  thinking off (from `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`).

- `src/subagent-tasks.rs`, `tests/fixtures/t3/nested-subagents.jsonl`: sub-agent `task_started`,
  `task_progress` and `task_notification` handling and the recorded nested sub-agent transcript (from
  `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts` and
  `testkit/fixtures/claude_nested_background_subagent_wake/claude_transcript.ndjson`).
- `src/drive/drive-background.rs`: moving foreground sub-agents to the background before a now steer (from
  `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`, `backgroundForegroundSubagents`).
- `src/session-scan.rs`: the 32 KB prefix read that finds each session's recorded folder (from T3 Code `apps/server/src/project/AgentSessionScanner.ts`).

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
