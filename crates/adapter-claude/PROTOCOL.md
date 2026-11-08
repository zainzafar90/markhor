# Claude Code CLI quirks

Quirks of the Claude Code CLI that Markhor does not yet handle or test. Checked against the code on 2026-11-08.

- Sign-in failures name no config dir, and a 403 that sign-in cannot fix gets the generic text. Unhandled, see `src/claude-failure.rs` and `src/result-class.rs`.
- Tool inputs and outputs can be huge (a Write body, large MCP results). Lines cap at 16 MB but stored content has no cap. Unhandled, see `src/claude-content.rs`.
- A `--session-id` already written by a crashed first spawn makes the CLI say "already in use". Resume depends only on the stored resume id. Unhandled.
- Approval reasons may carry terminal escape codes. Markhor does not strip them. Unhandled, see `src/claude-approval.rs`.
- Read-only reference folders only deny `Edit` rules. Bash redirects can still write there. Unhandled, see `src/permission-args.rs`.
- Reference folder names with glob characters go into the `Edit` deny rule unescaped. Unhandled, see `src/permission-args.rs`.
- Subagent frames and `task_notification` are dropped. Only task list updates get through. Subagent progress and failure stay hidden. Unhandled, see `src/claude-normalize.rs`.
- `/compact` can report `compact_result: "failed"` inside a success `result`. Markhor does not read it. Unhandled, see `src/context-window.rs`.
- New models stream no readable thinking unless `--thinking-display summarized` is passed. Markhor does not pass it. Unhandled, see `src/claude-launch.rs`.
- `xhigh` effort is offered on every non-Haiku model, though some models reject it. Unhandled, see `src/model-list.rs`.
- Only 4 inherited Claude markers are stripped from the child env. Others (session id, messaging socket, effort) can make it think it is nested. Unhandled, see `src/claude-launch.rs`.
- Bedrock, Vertex and custom base URLs send no `rate_limit_event`. Limits source is always "reported", so "no data" can read as zero used. Unhandled, see `src/claude-adapter.rs`.
- `settings.local.json` in a git worktree lives at the main checkout root. Markhor reads only `cwd/.claude`, so the resume model can be wrong. Unhandled, see `src/configured-model.rs`.
- A warm process keeps stale config after settings edits or a CLI upgrade. The warm fingerprint has no binary or settings mtime. Unhandled, see `server/src/warm/warm-policy.rs`.
- A history turn that ended on a synthetic API error message (`model: "<synthetic>"`) is not mapped to Failed. Unhandled, see `src/claude-verdict.rs`.
- Spawn can fail with a busy executable while the CLI auto-updates. Markhor fails the run with no retry. Unhandled, see `server/src/dispatch/dispatch-run.rs`.
- Daemons that call `setsid` leave the process group and outlive it. Only the group is killed. Unhandled, see `server/src/process/process-stop.rs`.
