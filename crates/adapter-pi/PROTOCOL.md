# pi RPC contract used by this adapter

Rewritten from deesign's pi driver notes (see NOTICE.md). Checked on 2026-10-25 against the
docs shipped with pi 1.4.0 (`@earendil-works/pi-coding-agent/docs/rpc*.md`, `json.md`,
`session-format.md`, `extensions.md`) and the same files on `earendil-works/pi` main.

## Facts the adapter relies on

- `pi --mode rpc` speaks JSONL, not JSON-RPC. Responses carry the command's `id`; events have
  none. Split on LF only (U+2028 is valid inside a record).
- One process per turn, like the other adapters: `--mode rpc --session-id <id>`, plus
  `--model <pattern>` when the turn names one. `--session-id` opens the project session with that
  id or creates it. Zenro picks the id (a UUID), as with Claude.
- Order: `get_state` (session id, file, model), then `prompt`. The prompt response's
  `data.disposition` (pi >= 0.99.0) is `started`, `queued` or `handled`; `handled` means no run.
- A run is over at `agent_settled` (not `agent_end`; retries and compaction can follow
  `agent_end`). `agent_settled.aborted` exists since 1.1.0. The final assistant `message_end` is
  authoritative: `stopReason` `error` fails the turn, `aborted` interrupts it.
- pi writes the session file once it holds a user message. A resumed turn whose `sessionFile`
  is missing is refused: `--session-id` would silently start an empty session.
- Interrupt is native: `clear_queue`, then `abort` (it answers once idle). No answer within the
  grace period: SIGTERM, then SIGKILL to the process group, as with the other adapters.
- pi starts shell tools in their own process groups (`detached: true` in `core/tools/bash.js`).
  While a tool runs, the adapter lists processes every 200 ms and records the groups of pi's
  descendants with their leaders' start times. Every SIGTERM or SIGKILL to pi's group (interrupt,
  watchdog, crash, turn end, adapter shutdown) also goes to those groups; one whose leader id now
  belongs to a process with another start time is left alone.
- Usage: pi's `input` already excludes cache reads and writes (checked in pi-ai's providers).
  `output` includes reasoning. `cacheWrite1h` is the 1 h subset of `cacheWrite`; without it the
  5 m / 1 h split is unknown. `cost.total` is pi's own catalog-price estimate. The run is the sum
  of what this process billed, from the same sources `get_session_stats` sums: assistant
  `message_end`s, `toolResult` `message_end`s that carry `usage` (nested model work; counted
  there only, not again from `turn_end`), `entry_appended` usage entries (cache warming) and
  compaction calls. The session total comes from `get_session_stats` after the run settles
  (no 1 h split there).
- History for `reconcile`: `<agent dir>/sessions/--<cwd with / as ->--/<time>_<id>.jsonl`, or
  `PI_CODING_AGENT_SESSION_DIR`, or a `sessionDir` in project then global `settings.json`.
  The agent dir is `PI_CODING_AGENT_DIR` or `~/.pi/agent`. The saved user text is the receipt
  text, or on a first turn with references the server's `Reference (read-only): …` lines and a
  blank line before it. Any other prompt pi saved since dispatch makes the verdict `Unknown`,
  never `NotStarted`; so does another prompt after the match, or a match saved in the 5 s
  clock slack before dispatch (an earlier turn never answers for this one).

## Permissions, questions, references

- pi has no approval channel and never asks questions itself; tools run under pi's own model
  (no prompts). Extensions can ask through `extension_ui_request`: `confirm` becomes a Zenro
  approval, `select`, `input` and `editor` become questions. An interrupt cancels open dialogs.
- Reference folders: when a turn has references, Zenro loads a tiny extension
  (`extension/reference-guard.ts`, written to a private temp folder per turn) that sends every
  `write` and `edit` path to the adapter through an `input` dialog. The adapter resolves it the way
  pi does (`@` prefix, `~` via Node's `path.join`, unicode spaces, `file://`), then follows every
  symlink, dangling ones too (40 at most), and answers `allow` or a denial, which pi returns to
  the model as a blocked tool call. Spellings it cannot match exactly (`~` without `HOME`, file
  URLs with a drive-letter segment such as `c:`) and paths it cannot inspect are denied. No
  answer blocks the write. The extension
  also registers a `zenro-reference-guard` command; the adapter checks `get_commands` before
  the prompt and fails the turn if pi did not load it.
- Sub-agents: pi has none built in, so the chat setting is a no-op.

## Known gaps

- `bash` can still write into a reference folder (the same gap as the other adapters).
- A tool that detaches a process and exits within one 200 ms scan escapes cleanup. Tool groups
  are not persisted, so after a Zenro crash the server's leftover cleanup stops only pi's group.
- Extension tools that write files without going through `write`/`edit` are not guarded.
- Steering is native in pi, but Zenro's adapter contract has no steer channel yet.
- A dialog pi times out on its own stays shown in Zenro until the turn ends (the contract has
  no "withdrawn" event). The adapter drops it at pi's `timeout`, so the silence watchdog resumes.
- `reconcile` reads the file in append order; branches made later in pi's TUI are not followed.
- pi turns a provider's missing cache counts into 0, so those zeros can't be told from unknown.
- The pi version is not checked; pi older than 0.99.0 (no `disposition`) may hang on
  extension commands until the silence watchdog.
