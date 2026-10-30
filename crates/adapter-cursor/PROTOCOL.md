# cursor-agent contract used by this adapter

Written 2026-10-31. Nothing here was checked against a live, signed-in Cursor: the only copy on the
build machine is `cursor-agent 2025.09.12-4852336`, signed out, and no prompt was run. Evidence tags:

- **[src]** read from that release's shipped JavaScript (`~/.local/share/cursor-agent/versions/2025.09.12-4852336/`,
  `index.js`, `chat-*.js`, `status-*.js`), or from its `--help`. The code was read, never executed.
- **[comet]**, **[t3]** only the competitors' code or README says so (see NOTICE.md).
- **[unverified]** a guess; the adapter is written to degrade, not to depend on it.

## Why the print CLI, not the SDK

comet and T3 Code both drive Cursor through `@cursor/sdk`, a beta Node package that embeds the agent runtime
and talks to Cursor's backend itself. Neither parses `cursor-agent` output, so there is no event parser to port.
Markhor uses the print CLI instead:

- One binary and one login (`cursor-agent login`), like the other adapters. The SDK has its own credentials
  that `cursor-agent login` does not set [comet].
- No managed Node install and no weekly-moving beta dependency.
- One child process per turn that Markhor owns as a process group, like Claude and Pi.

What it gives up, honestly: the SDK's model catalog, token usage, mid-turn steering, nested sub-agent
transcripts, and any approval channel. comet rejected the print surface because it is permission-free [comet];
see Permissions.

## Command

```
cursor-agent -p --output-format stream-json --force [--model <id>] [--resume=<chat id>]   (prompt on stdin)
```

- Binary: `MARKHOR_CURSOR_BIN`, else `cursor-agent` on `PATH`, else `agent` on `PATH` [t3].
- `-p`, `--output-format text|json|stream-json` (default `stream-json`), `--resume [chatId]`, `--model`,
  `-f/--force` are in `--help` [src]. `--resume=<id>` is used so the optional value cannot swallow the prompt;
  the CLI prints the same form itself [src].
- The prompt is never in argv, which any local user can read with `ps`. It goes on stdin, then stdin is closed:
  with a non-TTY stdin the CLI reads it to EOF (after its sign-in check), trims it, and a non-empty read becomes
  the prompt whatever argv held; the prompt argument is optional [src: `chat-*.js`, `let M=!process.stdin.isTTY`].
  Turn text is checked non-empty before a spawn. Not run against a live CLI. **A newer release that stops reading
  stdin would leave the CLI with no prompt; that fails loudly (no handshake), it does not run a wrong prompt
  [unverified].** The 2025.09.12 `--help` does not mention stdin, so this rests on the source.
- The CLI runs under a small `/bin/sh` launcher (`cursor-launcher.sh`) that `exec`s it, so the leader pid and the
  group id are the CLI's own. See Interrupt, stop, cleanup.
- cwd is the chat's folder. `CURSOR_CONFIG_DIR` is set when the chat has an account folder [src: the CLI reads
  it for its config root]. `MARKHOR_ORIGIN` marks the chat for previews.
- `cursor-agent --version` runs before each spawn (cached per path and mtime, 5 s). Older than 2025.9.12 is
  refused with `cursor-agent update`; an unreadable version runs. The minimum is the oldest release checked,
  not a known break.

## Stdout: JSON lines

Written by the print loop in `chat-*.js` [src]. Every record carries `session_id`.

| Line | Fields | Becomes |
| --- | --- | --- |
| `{"type":"system","subtype":"init"}` | `apiKeySource`, `cwd`, `session_id`, `model` (display name), `permissionMode` (always `"default"`) | `SessionStarted` (id and model) |
| `{"type":"user"}` | echo of the prompt | ignored |
| `{"type":"assistant"}` | `message.content[{type:"text",text}]`, one per text delta | `TextDelta` |
| `{"type":"tool_call","subtype":"started"}` | `call_id`, `tool_call` | `ToolCall` |
| `{"type":"tool_call","subtype":"completed"}` | `call_id`, `tool_call` with the result inside | `ToolResult` |
| `{"type":"result","subtype":"success"}` | `is_error:false`, `duration_ms`, `duration_api_ms`, `result` (all text), `request_id` | end: completed |

- Reasoning (`thinking-delta`) is dropped by the CLI, so there is no `ReasoningDelta` [src].
- `tool_call` is the protobuf message as JSON: one key naming the tool (`shellToolCall`, `readToolCall`,
  `editToolCall`, `writeToolCall`, `deleteToolCall`, `lsToolCall`, `globToolCall`, `grepToolCall`,
  `semSearchToolCall` appear in the CLI) holding `args` and, once completed, `result` [src]. Its `result` is
  a oneof, so it is one key: `success`, or for shell `failure`, `timeout`, `spawnError`, `rejected` [src].
  The adapter names the tool by stripping `ToolCall` (`shell` is shown as `bash`, `semSearch` as `search`),
  passes `args` as the input, and reads `content`, `stdout`, `output`, `message`, `error`, then `stderr`
  from the result for the output. **The exact fields inside each tool's `args` and `result` are
  [unverified]**: only shell's `exitCode`, `command`, and the oneof case names are in the CLI source. Any other
  shape still shows, as compact JSON. Both are cut at 32 KiB.
- The `result` record is the only success marker; the CLI exits right after. A `result` with `is_error: true`,
  or a `subtype` other than `success`, fails the turn with its `result` (or `error`) text. The 2025.09.12 CLI
  never writes that record on failure, so this branch is **[unverified]** and follows the shape of the success
  record. If no text streamed and the result carries some, the adapter shows the result text once.
- Lines that are not JSON objects (update notices) are skipped. Lone surrogates are repaired, not dropped.
- Unknown `type`s are ignored. A line over 16 MiB ends the stream.

## Session and resume

The id in `session_id` is Cursor's own chat id; Markhor's generated id is not passed to a first turn. The adapter
reports it in `SessionStarted` and the server stores it; later turns pass it as `--resume=<id>` [src]. Ids are
checked as 1 to 128 letters, digits, `-` or `_` before they reach argv. What `--resume` does with an unknown id
is **[unverified]**: the 2025.09.12 code prints "No previous chats found." only for the `-N` form.

`create-chat` exists (`cursor-agent create-chat` prints an id) [src] but is not needed.

## Models and effort

`--model <id>` takes ids like `gpt-5`, `sonnet-4`, `sonnet-4-thinking` [src: help text]. Thinking variants are
separate model ids, so there is **no effort setting**; a turn that carries one is refused. 2025.09.12 has no
way to list models, so `probe_models` is unsupported and the chat's model picker offers only Default. Newer
builds list models (`agent models`, `--list-models`) **[unverified]**; wiring that is the next step once a
newer build can be tried.

## Permissions

| Markhor mode | Cursor |
| --- | --- |
| `full_access` | `--force`: tool approvals are approved unless the user's own deny rules match [src] |
| `ask`, `auto_accept_edits`, `auto` | **do not exist** |
| plan mode | **does not exist** in 2025.09.12 (there is no `--mode`) |

Print mode cannot ask. Without `--force` the CLI auto-rejects every approval request [src], which would look
like a working "ask" mode but silently deny edits and commands. The server therefore offers `full_access` only
(the same as Pi), and the adapter refuses any other mode, plan, or effort. The user's own deny rules still
apply under `--force`: the CLI merges the `permissions` of its config with `.claude/settings.json` from the
project and the home folder [src]. Newer releases add `--mode plan|ask`, `--sandbox`, `--trust` **[unverified]**.

Reference folders (read-only) cannot be enforced: there is no hook to refuse a write path, and `--force` leaves
every write unguarded. A turn that carries references is therefore **refused before a spawn** with a plain
sentence, which the run shows as its failure (web and both phone apps print a failed run's error). Pi enforces
its references with a write guard, so it keeps them. There is no per-harness "references" capability in the
contract, so the project settings still offer them for a Cursor chat; the refusal happens at send (see debt).
Sub-agents: the chat setting is a
no-op (default off). Images: print mode takes none; a turn with images is refused and the composer's
"send as files" option is the way.

## Interrupt, stop, cleanup

- Stop sends SIGINT to the process group, the same as Ctrl-C: the CLI aborts and exits 130 ("Operation
  cancelled") [src]. No exit within the interrupt grace (5 s) sends SIGTERM, then SIGKILL after 2 s more.
  The turn ends `Interrupted`.
- The leader is watched with `waitid(WNOWAIT)` so its zombie pins the group id; no signal goes to a group id
  after the reap (the same ownership rule as Pi). A failed watch is not an exit.
- The child gets its own process group. The server records the leader for crash recovery: after `kill -9` the
  restart signals the group only while the recorded leader and start time still match, then settles the run.
  If the leader is gone but a child lives, the restart keeps the ownership record (the run is still marked
  unknown) and tries again on the next boot, until the whole group is confirmed gone.
- **Spawn-to-record window.** The server writes the group's identity after `start_turn` returns, so a `kill -9`
  in between would leave a group no restart can find. The prompt cannot wait for that write (the adapter has no
  signal back from the server), so the launcher closes the window by supervising instead: it keeps a pipe from
  the server on fd 3, a watcher in the group reads it, and when the server dies the pipe closes and the watcher
  sends TERM, then KILL 2 s later, to the group (the same idea as the script runner's supervisor). The CLI also
  needs about a second to start and only then reads the prompt from stdin, so a server that dies in the
  milliseconds before the record is written takes the group down before the prompt is read. What remains: the
  run is then marked unknown at the next boot although nothing ran; a tool that moved to another group or
  session is not reached (below); the watcher is a shell, so a SIGSTOP of the whole group stops it too.
- Dropping the handle or shutting the adapter down kills the group.
- Silence: 60 s to the first line, then 10 min between lines, six times that while a tool is open. Silence ends
  the turn `Unknown` (the queue pauses), because the agent may have acted.
- After the leader exits the group is killed and stdout is drained for at most 2 s. A tool in another group
  that inherited the pipe cannot hold the run open or grow the outbox past 256 events: reading pauses while
  the consumer is behind, and what was not read in 2 s is dropped (the turn is then `Unknown`).
- Warm parking is not used: each turn is a new process (`--resume` carries the context).

## Failures

- A `result` error, or an exit with no `result`, is classified from its text: signed out
  ("Authentication required to use Cursor Agent. Please run 'cursor-agent login'" is the CLI's own message
  [src]), usage limit, rate limit, overloaded, context full. All but the signed-out wording are guesses from
  other agents **[unverified]**.
- The CLI reports errors through one exit helper with status 1 [src]; whether the text goes to stdout or stderr
  was not confirmed. Both are read: stderr's last 12 lines (secrets redacted, 300 chars each) are appended to
  the error, and when the turn produced nothing and stderr names a class, the turn is `Failed` with that class
  (a signed-out CLI never reached the model).
- An exit or silence with no `result` is always `Unknown`, with or without output: the agent may have acted, so
  clients show "May have run" and the choice to mark it done, not a plain retry. Only a refusal proven before
  anything was delivered is `Failed`: no output at all, and stderr names a class. Stdout is bounded to 16 MiB
  a line and 256 undelivered events (reading pauses, the interrupt still works).
- Logs carry fixed text only: no prompt, output, stderr line or credential. Stderr is logged as a byte count; the
  server logs a run's end as its status, class and whether an error exists, never the text.

## Sign-in check and update (server)

`cursor-agent status` prints `Logged in`, `Not logged in`, `Partially authenticated (missing refresh token)`
or `Status check error: …` [src: `status-*.js`]. The server maps them to signed in, signed out, signed out, and
unknown. `Logged in as <name>` shows the name when a newer build prints it **[unverified]**. `status` and
`login` were not run here (they can open a browser). Update is `cursor-agent update`; login is
`cursor-agent login`; install is `curl https://cursor.com/install -fsS | bash` [t3 README, cursor.com/cli].
`CURSOR_API_KEY` or `--api-key` also authenticate [src]; Markhor sets neither.

## Not available in print mode

- **Cost and tokens**: no usage field in any record [src]. `Usage` is never sent, so the chat shows none.
- **Context fill, compaction, rate-limit readings**: none. `limits_source` is unsupported.
- **Steering, fork and rewind, model switch in place**: no.
- **Session history** (`reconcile`, import, session list): Cursor keeps chats under `~/.cursor` in a format this
  adapter does not read, so after a Markhor crash the verdict is `Unknown` (the queue pauses; nothing is re-sent).

## Known gaps

- Everything tagged [unverified] needs one signed-in turn: stdin handling on newer builds, the real tool
  `args`/`result` fields, the error record, `--resume` of a missing chat, and the class wording.
- A tool that detaches into another process group or session survives Stop and a server crash. Stop signals
  the CLI's own group; the Claude, Codex, Pi and OpenCode adapters and the script supervisor do the same, so
  this is the accepted limit everywhere and no containment (cgroups, a subreaper) was added. In docs/debt.md.
- No flag in the contract says a harness cannot keep references read-only, so the UI offers them.
- `agent` is a generic name: it is tried only when `cursor-agent` is not found.
