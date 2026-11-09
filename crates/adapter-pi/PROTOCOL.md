# pi RPC contract used by this adapter

Rewritten from deesign's pi driver notes (see NOTICE.md). Checked on 2026-10-25 against the
docs shipped with pi 1.4.0 (`@earendil-works/pi-coding-agent/docs/rpc*.md`, `json.md`,
`session-format.md`, `extensions.md`) and the same files on `earendil-works/pi` main.

## Facts the adapter relies on

- `pi --mode rpc` speaks JSONL, not JSON-RPC. Responses carry the command's `id`; events have
  none. Split on LF only (U+2028 is valid inside a record).
- One process per turn, like the other adapters: `--mode rpc --session-id <id>`, plus
  `--model <pattern>` when the turn names one. `--session-id` opens the project session with that
  id or creates it. Markhor picks the id (a UUID), as with Claude.
- Order: `get_state` (session id, file, model), then `prompt`. The prompt response's
  `data.disposition` (pi >= 0.99.0) is `started`, `queued` or `handled`; `handled` means no run.
  The prompt carries `streamingBehavior: "followUp"` so a busy pi queues it instead of
  refusing, and the turn's images as `images: [{type: "image", data: <base64>, mimeType}]`
  (key omitted when there are none). Images are read before pi starts; an unreadable file
  or a type outside png/jpeg/gif/webp fails the start (`InvalidRequest`, naming the file).
  The server caps each image at 10 MiB; the adapter adds no cap of its own. A failed
  `response` with no `id` while the prompt is unanswered is taken as its refusal (T3 sees
  pi send some rejections that way).
- A warm (parked) pi keeps a reader: dialogs an extension opens while parked are cancelled
  and other output is dropped. A run pi starts on its own (`agent_start` to `agent_settled`)
  marks the chat busy for the warm reaper; if it is still open when the next turn claims
  pi, that turn drops its frames and holds the prompt until its `agent_settled`.
- `get_session_stats` names the `sessionId`. When it is not the turn's (an extension switched
  sessions), the turn completes without those stats and pi is not parked, so the next turn
  opens Markhor's session again.
- A run is over at `agent_settled` (not `agent_end`; retries and compaction can follow
  `agent_end`). `agent_settled.aborted` exists since 1.1.0. The final assistant `message_end` is
  authoritative: `stopReason` `error` fails the turn, `aborted` interrupts it.
- pi writes the session file once it holds a user message. A resumed turn whose `sessionFile`
  is missing and whose `messageCount` is 0 (pi died before saving, or the file was removed) goes
  on in the empty session pi opened under the same id, after a `context_lost` notice, so the chat
  is not stuck resuming a file that will never exist. A missing file with earlier messages is
  refused.
- Before a cold spawn the adapter runs `pi --version` (cached per binary path and mtime, 5 s
  limit) and refuses pi older than 0.99.0 with an update message; an unreadable version runs.
- A run whose `message_end` failed is classified from pi's error text (rate or usage limit,
  overloaded, signed out, context full); pi aborting on its own is `aborted`. pi's stderr tail
  (secrets redacted) and exit status go into the error of a turn whose pi exited on its own.
- Frames and history lines are parsed leniently: lone UTF-16 surrogates become U+FFFD and null
  fields read as absent, so a final `message_end` is never dropped.
- The silence limit is six times longer while a tool started by `tool_execution_start` has no
  `tool_execution_end`. `auto_retry_start` shows one "retrying" notice from attempt 3, and
  attempts past 8 no longer count as output.
- Interrupt is native: `clear_queue`, then `abort` (it answers once idle). No answer within the
  grace period: SIGTERM, then SIGKILL to the process group, as with the other adapters.
- pi starts shell tools in their own process groups (`detached: true` in `core/tools/bash.js`).
  Markhor does not track those groups (see Known gaps). pi's exit is watched without reaping
  (`waitid` with `WNOWAIT`, every 20 ms): the zombie leader pins the group id. Every SIGTERM or
  SIGKILL (interrupt, watchdog, crash, turn end, adapter shutdown) goes only to pi's own group,
  and only while its leader is unreaped; nothing goes to that id after the reap, or after the
  exit watch fails. A failed watch is not an exit: an unsettled turn ends ("cannot watch the
  agent's exit"); a settled or interrupted one keeps its result. The final reap waits at most
  the kill grace; a pi still unreaped then turns the end into `unknown` (the queue pauses), with
  the reason in its error. Safety beats completeness: anything not provably ours is left running.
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
  The agent dir is `PI_CODING_AGENT_DIR` or `~/.pi/agent`. pi's prompt takes no
  client id, so the match is by text: the server passes exactly what was sent (older runs: the
  receipt text, matched with or without the `Reference (read-only): …` lines). A `/compact` run
  is `Completed` when a `compaction` entry was saved at or after dispatch, else `Unknown`. Any other prompt pi saved since dispatch makes the verdict `Unknown`,
  never `NotStarted`; so does another prompt after the match, or a match saved in the 5 s
  clock slack before dispatch (an earlier turn never answers for this one while the clock
  only moves forward; see Known gaps).
- Transcript boundary: before each dispatch the server asks `Adapter::transcript_boundary`; pi
  answers with the session file's byte length (0 when the file does not exist yet) and the
  server stores it per run (`run_transcript_boundaries`). `reconcile` gets it on
  `ReconcileRequest.transcript_boundary` and reads only entries after it, with timestamps
  no longer consulted, so a clock rollback cannot match an earlier turn. A file shorter than
  the boundary, or unreadable entries after it, make the verdict `Unknown`. Runs without a
  stored boundary (older runs, or a failed length read) fall back to the timestamp rules.

## Steering

- A steer is `{type: "steer", message}` with no `id`. This queue-only RPC cannot start
  an idle run. pi answers id-less (`command: "steer"`): `queued` after a `queue_update`, or
  `success: false` when it will not take it. Only one submission is in flight: steers wait
  until the prompt's own response, then each waits for the previous steer's answer.
- Delivered (`SteerDelivered`, once, in order) at a user `message_start` after the turn's
  own prompt: pi took the oldest held steer into the run. A refusal only drops that steer
  (logged, never delivered); the turn and later steers go on.
- No steer is written once the run settled, after an interrupt, or in a `/compact` turn; it
  stays undelivered and the server requeues it. If pi still holds a steer at
  `agent_settled`, the adapter waits for pending steer answers, then confirms `clear_queue`
  before parking. Missing or failed confirmation leaves the outcome unknown and prevents
  parking; that pi is stopped.

## Permissions, questions, references

- pi has no approval channel and never asks questions itself; tools run under pi's own model
  (no prompts). Extensions can ask through `extension_ui_request`: `confirm` becomes a Markhor
  approval, `select`, `input` and `editor` become questions. An interrupt cancels open dialogs.
- Reference folders: when a turn has references, Markhor loads a tiny extension
  (`extension/reference-guard.ts`, written to a private temp folder per turn) that sends every
  `write` and `edit` path to the adapter through an `input` dialog. The adapter resolves it the way
  pi does (`@` prefix, `~` via Node's `path.join`, unicode spaces, `file://`), then follows every
  symlink, dangling ones too (40 at most), and answers `allow` or a denial, which pi returns to
  the model as a blocked tool call. Spellings it cannot match exactly (`~` without `HOME`, file
  URLs with a drive-letter segment such as `c:` or an empty segment such as `//`) and paths it
  cannot inspect are denied. No answer blocks the write. The extension also registers a
  `markhor-reference-guard` command; the adapter checks `get_commands` before the prompt and
  fails the turn if pi did not load it.
- Sub-agents: pi has none built in, so the chat setting is a no-op.

## Known gaps

- `bash` can still write into a reference folder (the same gap as the other adapters).
- Processes a tool detaches into another process group (pi's `bash` does) are not stopped by
  Markhor, the same as Claude Code's and Codex's background shells. On the VPS, systemd's
  control-group kill covers them when the service stops.
- Extension tools that write files without going through `write`/`edit` are not guarded.
- The reference check runs before pi writes. A process that swaps a symlink or a missing
  parent between the check and the write can still steer pi's `write`/`edit` into a
  reference; only filesystem protection (permissions, a read-only mount) closes that window.
- After a Markhor crash, restart cleanup signals pi's group only while the recorded leader
  still has its recorded start time, read again before every signal. Members that outlive
  the leader are left running. On macOS that start time is `ps` `lstart` (whole seconds), and
  a short window remains between each check and its signal.
- Runs with no stored transcript boundary (dispatched before it existed, or the length read
  failed) still correlate by saved timestamps against the dispatch time. If the clock moves
  back between turns, an earlier identical prompt saved at or after the new dispatch time can
  answer for this turn (`Completed`), and a later prompt saved with an earlier time is not
  seen as a boundary.
- A dialog pi times out on its own stays shown in Markhor until the turn ends (the contract has
  no "withdrawn" event). The adapter drops it at pi's `timeout`, so the silence watchdog resumes.
  It reads `timeout` the way pi and Node do: falsy means no timer, under 1 ms or above
  2^31-1 ms fires at 1 ms, and fractions are cut to whole milliseconds. JSON turns pi's
  `Infinity` into `null`, read as no timer.
- `reconcile` reads the file in append order; branches made later in pi's TUI are not followed.
- pi turns a provider's missing cache counts into 0, so those zeros can't be told from unknown.
- A warm pi is not version-checked again; one upgraded underneath a parked process keeps running
  the old version until it is replaced.

## Unhandled quirks (checked 2026-11-08)

- When pi writes the session file is unverified. This file says once it holds a user message; another source says it waits for an assistant message. Check against the installed pi, since it decides how often the missing-file path runs.
- A run that ends without `agent_settled` (after `compaction_end` or `auto_retry_end`) waits out the silence watchdog. Only `agent_settled` settles a turn (`pi-frames.rs`). Unverified whether pi can do this. T3's recorded pi 1.0.0 runs always end `agent_end` then `agent_settled`; its only compaction was manual (`compact` answers, no run follows). T3 probes `get_state` for idle (not streaming, not compacting, `pendingMessageCount` 0) when a command-only prompt or compaction gives no `agent_settled`; we wait out the watchdog instead (no probe timer).
- T3 sends `clear_queue` before `abort` as we do, but its comment says a plain `abort` misses a manual compaction, so it ends pi's process then. We send `abort` in a `/compact` turn too; unverified against a real pi. T3 also reserves `--session-id` so a user's extra launch arguments cannot override it.
- The prompt always sends `streamingBehavior: "followUp"` (`pi-wire.rs`), but no test checks it. Handled, no test.
- Ask and plan modes are refused (`control-args.rs`) because pi has no approval hook. A guard extension could send `confirm` for `bash`, `write` and `edit`. Unhandled.
- The `--thinking` level is passed as given (`control-args.rs`). A level the model lacks is not clamped before spawn. Unhandled.
