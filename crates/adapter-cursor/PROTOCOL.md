# cursor-agent contract used by this adapter

Written 2026-10-31, updated the same day against a live, signed-in `cursor-agent 2026.10.22-27dcf5f`. Evidence tags:

- **[live]** seen on 2026.10.22-27dcf5f: recordings in `tests/fixtures/frames/live-*.jsonl` (paths scrubbed), `--help`,
  `--list-models`, `status`, and three short prompts in empty scratch folders.
- **[src]** read from shipped JavaScript or `--help` (2025.09.12 or 2026.10.22). Read, never executed.
- **[comet]**, **[t3]** only the competitors' code or README says so (see NOTICE.md).
- **[unverified]** a guess; the adapter degrades instead of depending on it.

## Why the print CLI, not the SDK

comet and T3 Code drive Cursor through `@cursor/sdk`, a beta Node package with its own credentials that
`cursor-agent login` does not set [comet]. Markhor uses the print CLI: one binary, one login, no managed Node install,
one child process per turn that Markhor owns as a process group, like Claude and Pi. It gives up the SDK's approval
channel, mid-turn steering and nested sub-agent transcripts.

## Command

```
cursor-agent -p --output-format stream-json --force [--model <id>] [--resume=<chat id>]   (prompt on stdin)
cursor-agent -p --output-format stream-json --mode plan --trust [...]                      (plan mode)
```

- Binary: `MARKHOR_CURSOR_BIN`, else `cursor-agent` on `PATH`, else `agent` on `PATH` [t3].
- **Prompt on stdin works [live]**: the run replied to a prompt that was only on stdin. It is never in argv, which any
  local user can read with `ps`. Turn text is checked non-empty before a spawn.
- `--resume=<id>` keeps the chat [live]. The `=` form stops the optional value swallowing the prompt.
- The CLI runs under a small `/bin/sh` launcher (`cursor-launcher.sh`) that `exec`s it, so the leader pid and the
  group id are the CLI's own. See Interrupt, stop, cleanup.
- cwd is the chat's folder. `CURSOR_CONFIG_DIR` is set when the chat has an account folder [src]. `MARKHOR_ORIGIN`
  marks the chat for previews.
- `cursor-agent --version` runs before each spawn (cached per path and mtime, 5 s). Older than 2025.9.12 is refused
  with `cursor-agent update`; an unreadable version runs. **The minimum is unchanged on purpose:** 2025.09.12 is not
  known broken for ordinary turns. `--mode` and `--list-models` need a newer release (2025.09.12 has no `--mode`);
  which release added them is unknown. An older CLI fails a plan turn on the unknown option (the run ends `Unknown`
  with the CLI's stderr in the error) and keeps the Default-only picker. Only 2026.10.22 has run live.
- `--stream-partial-output` is not used. Without it each `assistant` record is a whole message [live]; its effect
  on the final `result` text is unverified.

## Stdout: JSON lines

Every record carries `session_id` [live]. Unknown `type`s are ignored.

| Line | Fields | Becomes |
| --- | --- | --- |
| `system` / `init` | `apiKeySource`, `cwd`, `session_id`, `model` (display name, `Auto`), `permissionMode` (`default`) | `SessionStarted` |
| `user` | echo of the prompt | ignored |
| `thinking` / `delta` | `text`, `timestamp_ms` | `ReasoningDelta` |
| `thinking` / `completed` | none | ignored |
| `assistant` | `message.content[{type:"text",text}]`; a whole message, not a token delta | `TextDelta` |
| `tool_call` / `started`, `completed` | `call_id`, `tool_call` | `ToolCall`, `ToolResult` |
| `interaction_query` request, response | plan mode only; the CLI answers itself | ignored |
| `result` / `success` | `duration_ms`, `duration_api_ms`, `is_error`, `result`, `request_id`, `usage` | `Usage`, then the end |

- **Thinking [live]** streams as `ReasoningDelta`, like the other adapters. It never counts as output: it is not an
  action, so an exit after only thinking is still "no output".
- **`tool_call` [live]** has the tool key (`shellToolCall`, `readToolCall`, `editToolCall`, `createPlanToolCall`, ...)
  beside siblings (`toolCallId`, `startedAtMs`, `description`, `hookAdditionalContexts`), so the tool is the one key
  ending in `ToolCall`. Shell `args` carry parser internals; the adapter shows only `{"command": ...}` and names the
  tool `bash`. A completed shell result is `{success:{exitCode,stdout,stderr,...}, isBackground:false}`: the oneof
  is the key whose value is not a bool; output is `stdout` then `stderr`. Failure kinds (`failure`, `timeout`,
  `rejected`) are from the source [src]; their field names inside are **[unverified]** and any shape still shows as
  compact JSON. Input and output are cut at 32 KiB.
- **Plan mode [live]**: the plan text exists only in `createPlanToolCall.args.plan`, so the adapter also shows it as
  text.
- **Usage [live]**: `usage` is `{inputTokens, outputTokens, cacheReadTokens, cacheWriteTokens}`. `inputTokens` is
  uncached (a resumed turn had 182 input beside 15360 cache-read). They map to `TokenCounts`; there is no cost field,
  so cost stays unreported. It is sent as `completeness: children_unknown`, since sub-agent spend is not known to be
  inside. No session total is given. Without a complete `usage` nothing is sent.
- `result.result` is all assistant text joined [live]. `is_error: true` or a `subtype` other than `success` fails
  the turn with its text; the live CLI never produced one, so this branch is **[unverified]**.
- Lines that are not JSON objects are skipped. Lone surrogates are repaired. A line over 16 MiB ends the stream.

## Session and resume

The adapter reports `session_id` in `SessionStarted`; later turns pass it as `--resume=<id>` [live]. Ids are checked
as 1 to 128 letters, digits, `-` or `_` before argv.

**An unknown id does not fail [live]**: the CLI exits 0, starts a fresh chat, reuses the given id in `init`, and the
usage looks like a new chat (`live-unknown-resume.jsonl`). A lost chat therefore silently loses its context, and
nothing in the stream, the exit code or `init` tells it apart. The adapter shows no notice and uses no heuristic.
The one candidate signal is the chat's folder under the CLI's chats directory (`<config root>/chats/<hash>/<id>/`)
existing before the resume; it was seen for real chats and appears after a bad resume, but it is an unpublished
layout seen on one machine and unproven under `CURSOR_CONFIG_DIR`. `cursor-agent ls` is interactive. Known limit,
in docs/debt.md.

## Models and effort

`cursor-agent --list-models` [live] prints `Available models`, a blank line, then `id - Label`. The default line ends
`(current, default)`; labels hold zero-width marks and doubled spaces. The adapter's `probe_models` runs it (4 s, no
stdin), strips those, marks the `default` line, and offers the ids as `--model <id>` (`ModelSource::Agent`). A CLI
that answers "unknown option" is `Unsupported`, so the picker keeps Default only; any other failure or an empty list
is an error, never an empty picker. A `models` subcommand also exists; not used. Thinking and speed variants are
separate ids, so there is **no effort setting**; a turn that carries one is refused. `--model auto` (the default
id) is **[unverified]** on a turn.

## Permissions

| Markhor | Cursor |
| --- | --- |
| `full_access` | `--force` |
| plan mode on | `--mode plan --trust`, no `--force` [live: the file was not created; the plan came back] |
| `ask`, `auto_accept_edits`, `auto` | **do not exist** |

- **Print mode cannot answer approvals [live].** Without `--force` a shell call was rejected (twice in a row) while a
  workspace file edit ran. There is no approval request in the stream to answer, so no "ask" mode is offered; the
  server offers `full_access` plus plan. The user's own deny rules still apply under `--force` [src].
- `--mode ask` (read-only Q&A) is **not mapped**: Markhor's Ask means "ask before acting", not read-only.
- `--trust` is passed only in plan mode: on a folder the CLI had not seen, a run without `--force` stopped with a
  "Workspace Trust Required" prompt [live, with `--workspace`]; `--force` implies it. Plan mode on a never-trusted
  folder through cwd is **[unverified]**.
- **Sandbox, not used.** `--sandbox enabled|disabled` is a per-run override of the config's sandbox mode; the policy
  is `workspace_readwrite`, and extra writable or read-only paths come only from `~/.cursor/sandbox.json` or the
  project's `.cursor/sandbox.json` [src], so references could be allowed only by writing config the user owns, which
  Markhor will not do. A live run with `--force --sandbox enabled` still wrote outside the workspace, but the target
  was under the temp folder (writable by default), so it proved nothing either way. **A live proof is still needed**
  (a target outside temp, without `--force`). Until then references are refused and no turn passes `--sandbox`; a
  test enforces the second.
- A turn with references is refused before a spawn with a plain sentence. Pi enforces references with a write guard.
  Sub-agents: the setting is a no-op. Images: print mode takes none; a turn with images is refused.

## Interrupt, stop, cleanup

- Stop sends SIGINT to the process group (Ctrl-C): the CLI exits 130 ("Operation cancelled") [src]. No exit within
  5 s sends SIGTERM, then SIGKILL after 2 s more. The turn ends `Interrupted`.
- The leader is watched with `waitid(WNOWAIT)` so its zombie pins the group id; no signal goes to a group id after
  the reap (Pi's rule). A failed watch is not an exit.
- The server records the leader for crash recovery: after `kill -9` the restart signals the group only while the
  recorded leader and start time still match, then settles the run. If the leader is gone but a child lives, the
  ownership record stays (the run is still marked unknown) until the whole group is gone.
- **Spawn-to-record window.** The launcher keeps a pipe from the server on fd 3; a watcher in the group sends TERM,
  then KILL 2 s later, when the server dies. A server that dies before the record is written takes the group down
  before the prompt is read. What remains: the run is marked unknown at the next boot although nothing ran; a tool
  that moved to another group or session is not reached; the watcher is a shell, so a SIGSTOP of the group stops it.
- Dropping the handle or shutting the adapter down kills the group.
- Silence: 60 s to the first line, then 10 min between lines, six times that while a tool is open. Silence ends the
  turn `Unknown` (the queue pauses), because the agent may have acted.
- After the leader exits the group is killed and stdout is drained for at most 2 s; the outbox is capped at 256
  events (reading pauses while the consumer is behind). What was not read in 2 s is dropped (the turn is `Unknown`).
- Warm parking is not used: each turn is a new process.

## Failures

- A `result` error, or an exit with no `result`, is classified from its text: signed out ("Authentication required
  to use Cursor Agent. Please run 'cursor-agent login'" [src]), usage limit, rate limit, overloaded, context full.
  All but the signed-out wording are guesses **[unverified]**.
- Stderr's last 12 lines (secrets redacted, 300 chars each) are appended to the error; when the turn produced
  nothing and stderr names a class, the turn is `Failed` with that class.
- An exit or silence with no `result` is always `Unknown`: the agent may have acted. Only a refusal proven before
  anything was delivered is `Failed`.
- Logs carry fixed text only: no prompt, output, stderr line, model list or credential. Stderr is logged as a byte
  count; the server logs a run's end as status, class and whether an error exists.

## Sign-in check and update (server)

`cursor-agent status` [live] prints `✓ Logged in as <email>`. The server maps `Logged in`, `Not logged in`,
`Partially authenticated` and `Status check error` to signed in, signed out, signed out and unknown, and shows the
name after `as`. The signed-out lines are from the source [src]. Update is `cursor-agent update`; login is
`cursor-agent login`; install is `curl https://cursor.com/install -fsS | bash` [t3 README]. `CURSOR_API_KEY` or
`--api-key` also authenticate [src]; Markhor sets neither. The adapter never reads the CLI's credential files.

## Not available in print mode

- **Cost**: no field. **Context fill, compaction, rate-limit readings**: none (`limits_source` is unsupported).
- **Steering, fork and rewind, model switch in place**: no.
- **Session history** (`reconcile`, import, session list): chats live under the CLI's config folder in a format this
  adapter does not read, so after a Markhor crash the verdict is `Unknown` (nothing is re-sent).

## Still unverified

Failure records (`is_error: true`, shell `failure` / `timeout` / `rejected` fields) and the class wording; `--model
auto` and the other listed ids on a turn; plan mode on a never-trusted folder; `--resume` and `--list-models` with
`CURSOR_CONFIG_DIR`; whether `usage` includes sub-agents; whether `--sandbox enabled` blocks a write outside the
workspace; behaviour on any release but 2026.10.22 (2025.09.12 read from source only). Also: a tool that detaches
into another process group or session survives Stop and a crash (the accepted limit in every adapter; docs/debt.md),
and `agent` is a generic name tried only when `cursor-agent` is not found.
