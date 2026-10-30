# OpenCode and pi adapters: corner cases vs T3 Code and Zeron

Date: 2026-10-25. Scope: `crates/adapter-opencode`, `crates/adapter-pi`, and how `crates/server` drives them
(dispatch, reconcile, warm chats). References were read only: T3 Code (`~/explore/t3code`) and Zeron
(`~/explore/comet`). Their code is evidence of what breaks in practice, not a design to copy.

Path shorthand:

- `T3oc/` = `packages/provider-opencode/src/server/`, `T3v2` = `T3oc/v2/adapter.ts`
- `T3pi/` = `packages/provider-pi/src/server/`
- `Zoc` = `crates/harness/src/opencode/mod.rs`, `Zpi/` = `crates/harness/src/pi/`
- `oc/` = `crates/adapter-opencode/src/`, `pi/` = `crates/adapter-pi/src/`

Severity: **high** = a turn hangs, runs unseen, loses safety, or a chat gets stuck for good; **medium** = a wrong
or unclear outcome a retry fixes; **low** = polish or a missing feature. "verify" = a wire fact the references
disagree on or that only a live run can settle.

Where Markhor is already ahead: OpenCode binds port 0 and reads the port from the listening line, so there is no
port race (T3 and Zeron pick a port first and retry `EADDRINUSE`, `Zoc:333`). pi's process-group ownership
(`WNOWAIT` watch, `pi/leader-exit.rs`), dialog timeouts (`pi/dialog-timeout.rs`) and the reference guard are
more careful than either reference.

## Top 10 high-severity gaps

1. **OpenCode: a busy session at turn start.** The prompt is sent with `delivery: queue` (`oc/api.rs:144`) and the
   normalizer starts the turn on any delta or step of the session (`oc/normalize.rs:105-123`). If the session is
   still running (an interrupt that timed out at `oc/drive.rs:145`, or a background sub-agent waking its parent),
   that old run's text is shown as this turn's, its end ends this turn, and the queued prompt then runs unseen.
   T3 tracks busy sessions and checks `session.active()` first (`T3v2:2270-2285`, `T3v2:3507-3530`).
2. **OpenCode: endless provider retries never time out.** `session.retry.scheduled` is ignored but still counts
   as activity (`oc/wire.rs:153`, `oc/drive.rs:159`), so the silence watchdog never fires. Zeron reports at
   attempt 3 and aborts at 8 (`Zoc:164-165`, `Zoc:3664-3700`).
3. **OpenCode: sub-agent sessions outlive a stop, and nested ones are invisible.** An interrupt reaches only the
   parent (`oc/interrupt.rs:53`). Background sub-agents keep running and spending on the shared server
   (`Zoc:1361` aborts them; T3 `stopStrays`, `T3v2:3151`). Only direct children are tracked
   (`oc/normalize.rs:80`), so a grandchild's permission ask is never shown and the turn hangs 10 minutes.
4. **OpenCode: the shell permission name (verify).** Markhor's rules say `bash` (`oc/turn-controls.rs:22-24`). T3's
   2.x adapter says `shell` (`T3v2:378`) while its 1.x one says `bash` (`T3oc/OpenCodeRuntime.ts:523`). If 2.x
   renamed it, Ask and Auto-accept-edits modes let every shell command run without a prompt.
5. **OpenCode: prompts have no idempotent id.** Any non-2xx answer is final (`oc/recover.rs:32-37`), so a 5xx
   after the server took the prompt ends the turn as failed while OpenCode keeps working, with no interrupt
   sent. Reconcile then matches by text and time (`oc/history_judge.rs:108-114`). T3 and Zeron mint the message
   id themselves and check for it before any retry (`T3v2:557-561`, `T3v2:533-540`, `Zoc:3366`, `Zoc:3415`).
6. **pi: a resume of a session that was never written strands the chat.** The server resumes once a session id
   was reported (`server/src/queue/queue-claim.rs:87`). If pi died before it saved the file, every later turn
   fails "pi has no saved session" (`pi/session-state.rs:21`). Zeron starts a new session with a visible
   notice (`Zpi/mod.rs:376-380`) and records proven-empty sessions (`Zpi/sessions.rs:81`).
7. **pi: a parked warm pi is not read.** While parked, nobody reads stdout (`pi/warm-pi.rs:17-25`, `:72`). An
   extension that starts its own run or opens a dialog fills the pipe and blocks pi, and its leftover frames
   (`agent_settled`, dialogs) land in the next turn, which can end it early (`pi/frames.rs:94`). Zeron treats
   UI requests outside a run and extension-started runs explicitly (`Zpi/mod.rs:242`, `:1027`).
8. **OpenCode: a hung server shows "Working" for 10 minutes.** Only the 600 s silence watchdog
   (`oc/adapter.rs:39`) catches a stopped or wedged server; SSE heartbeats are dropped as comments
   (`oc/sse.rs:151-162`). Zeron uses heartbeats, a health probe and a wedge budget (`Zoc:105-125`) and a 60 s
   prompt-to-first-event bound (`Zoc:168`).
9. **OpenCode: one server forever.** The server starts once and is only replaced when it dies
   (`oc/server.rs:90-110`). A binary upgrade, `opencode auth login` or an `opencode.json` edit is not seen
   until Markhor restarts, and if Markhor crashes while no run is open, boot cleanup cannot find the server
   (`server/src/process/process-record.rs:39-44` reads only running runs). T3 stops it after 30 s idle
   (`T3oc/OpenCodeServerOwner.ts:11`) and keeps a crash ledger (`T3oc/OpenCodeServerLedger.ts:186`, `:243`).
10. **pi: no version gate and no exit cause.** pi older than 0.99 answers without `disposition`, so a handled
    command waits out the watchdog (known gap in `crates/adapter-pi/PROTOCOL.md`). A pi that exits early (bad
    `--model`, missing key, a load error) ends as "turn never reached the agent", with stderr only at debug
    (`pi/warm-pi.rs:92-97`). Zeron refuses pi < 0.85.1 and puts the stderr tail in crash errors
    (`Zpi/mod.rs:141-147`, `:442-457`); T3 sets a minimum of 0.80.5 (`T3pi/status.ts:65`).

## OpenCode

| Case | What happens | T3 | Zeron | Markhor | Sev | Best approach for Markhor |
|---|---|---|---|---|---|---|
| Busy session at turn start | old run's frames are taken as this turn's | `T3v2:2270-2285`, `:3507-3530` | `Zoc:3642-3655` (idle confirmed twice) | missing (`oc/normalize.rs:105-123`) | high | before the prompt, `GET /api/session/active`; if busy, interrupt and fail "still stopping"; start the turn only at an `execution.started` after the prompt is accepted |
| Endless provider retry | watchdog reset forever | shows it, `T3v2:1063`, `:2117` | report at 3, abort at 8, `Zoc:3664-3700` | missing (`oc/wire.rs:153`) | high | parse `session.retry.scheduled`; show the attempt as a notice; interrupt and fail past N attempts or a total retry budget |
| Background sub-agents on stop | keep running and spending | `stopStrays` `T3v2:3151` | `abort_children` `Zoc:1361`, budget `:160` | missing (`oc/interrupt.rs:53`) | high | interrupt every watched child session with a bound, then the parent |
| Nested sub-agents (grandchildren) | their asks are ignored, turn hangs | owners map, `T3v2:2286-2297` | direct only, `Zoc:3747` | direct only (`oc/normalize.rs:80`) | high | track any session whose parent is watched, with the existing cap |
| Wake turns (OpenCode starts a run alone) | runs unseen; confuses the next turn | `onWake` `T3v2:2164` | n/a | missing | medium | after `Ended`, the next turn's busy check covers it; later, report it as an agent-started turn |
| `bash` vs `shell` rule name | Ask mode may not gate shell | `shell` `T3v2:378` | no rules | `bash` (`oc/turn-controls.rs:22`) | high (verify) | check 2.x live; send both names until confirmed |
| Prompt idempotency | 5xx counted as failure; duplicate risk on retry | minted ids `T3v2:557`, clear-rejection set `:533` | `deliver_prompt` `Zoc:3366`, `:3415` | missing (`oc/recover.rs:32`) | high | mint an ascending `msg_` id, send it as `id`; 4xx = rejected, 5xx/timeout = look for the id; reconcile by id |
| Hung or stopped server | 10 min "Working" | stream lost = fail | heartbeat, probe, wedge `Zoc:105-125` | 600 s watchdog only | high | track the last frame including `: heartbeat`; past ~45 s probe `/api/info`; fail on no answer |
| No first event after prompt | slow failure for a dead provider | n/a | 60 s stall bound `Zoc:168`, hint `:172` | missing | medium | short bound from accepted prompt to the first session frame |
| Server lifetime | old binary, stale auth and config | idle stop 30 s `T3oc/OpenCodeServerOwner.ts:11`, exit watch `:70` | one server per run | forever (`oc/server.rs:90`) | high | stop after an idle period with no turn; restart when `opencode --version` or the binary's mtime changes |
| Orphan after a Markhor crash | idle server survives the crash | ledger `T3oc/OpenCodeServerLedger.ts:186`, `:243` | per-run server, `kill_on_drop` | only running runs (`server/src/process/process-record.rs:39`) | medium | record the server group as its own row, cleaned at boot like warm chats |
| Startup: locked DB, migration race | first start fails | retry 3x on `database is locked` `T3oc/OpenCodeRuntime.ts:119`, `:873-893` | 4 retries `Zoc:282-333` | missing (`oc/server_start.rs:18`) | medium | retry spawn on those stderr lines, with backoff |
| Slow cold start (plugins, MCP) | fails at 30 s | 30 s `T3oc/OpenCodeRuntime.ts:86` | 300 s, env override `Zoc:86` | 30 s (`oc/adapter.rs:37`) | medium | longer start limit, configurable |
| Version and generation | a 1.x server times out with no reason | min 1.14.19, v1/v2 `T3oc/OpenCodeRuntime.ts:47`, `T3oc/versionProbe.ts:30` | both wires `Zoc:671-757` | v2 only, no check (`oc/ready.rs:30`) | medium | read `/api/info` version; refuse < 2.x with a clear message |
| Inherited `OPENCODE_SERVER_USERNAME` | 401, "rejected the server password" | n/a | sets the username `Zoc:897` | not set (`oc/launch.rs:96`) | low | also set `OPENCODE_SERVER_USERNAME=opencode` |
| Fresh server lists no models or agents | default model lookup may fail | repeat until listed `T3v2:2719-2723` | plugin-settle poll `Zoc:20` | single call (`oc/setup.rs:80`) | low | short repeat on an empty list |
| Missed asks after reconnect | new asks found; stale ones kept | lists and cancels vanished asks `T3v2:2590-2614` | `pending_requests` `Zoc:1317` | adds only (`oc/approval_recover.rs:19`) | medium | drop pending ids that the lists no longer show |
| Children created during a stream gap | their asks never listed | `session.active()` scan `T3v2:2551` | 1.x lists children | missing | low | list the root's children on reconnect |
| Reconnect gives up | turn fails after ~11 s | 5 x 2 s `T3v2:524` | 40 x 250 ms `Zoc:102` | 5 x 200 ms (`oc/recover.rs:12`) | low | fine; tie it to the server liveness check above |
| Permission / form reply fails | agent waits, turn hangs 10 min | retry once, 10 s `T3v2:545-551` | 3 tries, 404 = settled `Zoc:3514` | one try, warn only (`oc/approval_drive.rs:63`) | medium | retry transient failures; treat not-found as settled; fail the turn if it never lands |
| Decline message | model often retries the denied call | steering note `T3v2:402` | n/a | "Denied in Markhor" (`oc/approval_api.rs:7`) | low | say "do not retry; continue without it" |
| Rate limit vs auth vs quota | all one "failed" | classed `T3v2:2128-2141` | 1.x error chip `Zoc:3707` | text only (`oc/payload.rs:52`) | medium | keep the error type; map rate-limit and quota to a distinct reason |
| Errors with no session id | global provider failure lost | n/a | still shown `Zoc:3707` | dropped (`oc/wire.rs:64`) | low | surface session-less errors to every running turn |
| Rule merging with `opencode.json` | Markhor's last-match rules override the user's denies in Auto-accept-edits and Full access | same override, plus plan path rules `T3v2:369-386`, `:2712` | sets no rules | `oc/reference.rs:34`, `oc/turn-controls.rs:20` | medium | read the agent's rules (`/api/agent`) and re-append the user's `deny` rules after ours, except reference rules |
| Compaction start / failure | failure shows as nothing | started, ended, failed `T3v2:2094-2103` | n/a | ended only (`oc/wire.rs:100`) | low | handle `compaction.failed` as a notice |
| Forms that are not questions | answered as questions | refuses unsupported fields `T3v2:412-440` | only `kind: question` `Zoc:4960-4968` | all forms (`oc/normalize.rs:89`) | low | answer only question forms; cancel the rest with a clear message |
| Slash commands | `/review` reaches the model as text | commands list | `/command` route `Zoc:3227` | sent as prompt | low | route a leading known command to `/api/session/{id}/command` |
| Huge tool output | full text into events and the DB | n/a | 4 KiB cap `Zoc:4554` | no cap; 16 MiB SSE, 32 MiB reply limits (`oc/sse.rs:14`, `oc/http.rs:12`) | medium | cap tool output in events for all adapters, keep a "truncated" mark |
| Images / attachments | not supported | file parts `T3oc/OpenCodeRuntime.ts:450-500` | file URLs `Zoc:3135` | contract has none | low | when the contract gets attachments, send `file:` URLs |
| Fork, steer | not offered | both | steer | `steer: false` (`oc/adapter.rs:88`) | low | later; contract change first |
| Todos | shown as a plain tool | n/a | `todowrite` typed `Zoc:4609` | generic | low | map `todowrite` when the UI has todos |

## pi

| Case | What happens | T3 | Zeron | Markhor | Sev | Best approach for Markhor |
|---|---|---|---|---|---|---|
| Resume of a session pi never saved | every later turn fails; the chat is stuck | `new_session` / `switch_session` by file `T3pi/adapter.ts:2141-2160` | new session plus notice `Zpi/mod.rs:376-380`; empty-session proof `Zpi/sessions.rs:81` | refused (`pi/session-state.rs:21`) | high | when the file is missing and `messageCount` is 0, start fresh with a visible "without the earlier context" notice and report the id again |
| When pi writes the file (verify) | decides how often the case above hits | n/a | "defers file creation until an assistant message" (`Zpi/PROTOCOL.md`) | "once it holds a user message" (`crates/adapter-pi/PROTOCOL.md`) | medium | check against pi 1.4 `SessionManager`; fix PROTOCOL.md either way |
| Parked pi is not read | pipe fills, pi blocks; stale frames end the next turn | one reader for the whole process | UI requests outside a run cancelled `Zpi/mod.rs:1027`; extension runs are new runs | no reader while parked (`pi/warm-pi.rs:17-25`, `:72`) | high | keep a reader task while parked: cancel dialogs, log and drop events; a run that starts while parked unparks and kills the process |
| Extension switches the session (new, switch, fork) | Markhor keeps the old id; the next resume opens the wrong session | lifecycle `cancelled` checked `T3pi/adapter.ts:2158` | identity refreshed at every state barrier `Zpi/mod.rs:912-925` | checked once at boot (`pi/session-state.rs:10-16`) | medium | ask `get_state` after `agent_settled`; a changed `sessionId` fails the turn or is reported as the new native id |
| Run ends without `agent_settled` (verify) | turn waits for the 600 s watchdog | settle probe for command-only prompts `T3pi/adapter.ts:1954` | re-check state after `compaction_end` / `auto_retry_end` `Zpi/mod.rs:1128-1131` | only `agent_settled` (`pi/frames.rs:94`) | medium | after those events, `get_state`; settle when not streaming and not compacting |
| Idle with queued input | turn waits on input pi will not start | n/a | `pendingMessageCount` poll, 15 s bound `Zpi/mod.rs:35`, `:946-975` | missing | low | read `pendingMessageCount` in the settle check; clear it with `clear_queue` |
| Old pi without `disposition` | handled command waits out the watchdog | min 0.80.5 `T3pi/status.ts:65` | min 0.85.1 `Zpi/mod.rs:141-147`; state barrier for old versions (`Zpi/PROTOCOL.md`) | no check (known gap) | high | run `pi --version` once per binary; refuse below 0.99 with a clear message |
| pi exits before the protocol starts | "turn never reached the agent", no cause | exit diagnosis `T3pi/rpc.ts:139` | stderr tail in the error `Zpi/mod.rs:172`, `:442-457` | stderr at debug only (`pi/warm-pi.rs:92-97`) | medium | keep the last few stderr lines (redacted, capped) and add them to the end error |
| Prompt rejection without an id (verify) | rejection ignored; turn hangs | rejections "return later as id-less response records" `T3pi/adapter.ts:2543-2546`, matched by `command` `:1950` | n/a | matched by id only (`pi/frames.rs:45-55`) | medium | also take `{type: response, command: "prompt"}` with no id as the prompt's answer |
| Prompt while pi is busy | pi refuses the prompt | always `streamingBehavior: "steer"` `T3pi/adapter.ts:2500` | steer mode `Zpi/PROTOCOL.md` | plain prompt (`pi/wire.rs:59`) | low | send `streamingBehavior: "followUp"` so a busy pi queues instead of refusing |
| Lone UTF-16 surrogate in a frame | serde rejects the line; `message_end` or a tool result is lost | n/a | repaired to U+FFFD `Zpi/rpc.rs:180-192` | dropped (`pi/wire.rs:24`, `pi/frames.rs:37`) | medium | repair unpaired `\uD800-\uDFFF` escapes before parsing |
| Very large lines | unbounded memory | record cap, drops oversized `T3pi/rpc.ts:93-117` | 32 MiB cap `Zpi/rpc.rs:15` | unbounded `lines()` (`pi/warm-pi.rs:62`) | low | read with a byte cap; skip oversized lines with a warning |
| Tool approval | Markhor refuses every mode but Full access | permission hook extension for Supervised `T3pi/adapter.ts:98`, `:454` | confirm dialogs as questions `Zpi/ui.rs:18-30` | refused (`pi/control-args.rs:8`) | medium | grow the guard extension into an approval hook: `tool_call` sends `confirm` for `bash`, `write`, `edit` in Ask modes; the dialog path already exists |
| `bash` writing into references | reference folders writable by shell | hook can gate `bash` | n/a | known gap (`crates/adapter-pi/PROTOCOL.md`) | medium | with the approval hook, `bash` in Ask mode needs a yes; in Full access keep the gap documented |
| Detached tool processes | survive stop and crash | agent scope reaps them after pi exits `T3pi/adapter.ts:476-503` | owned group only | known gap | medium | on Linux run pi in its own cgroup (systemd scope) and kill the cgroup; on macOS document |
| Thinking level the model lacks | pi errors or ignores it | clamps; `xhigh`/`max` need opt-in `T3pi/thinkingCapabilities.ts:5`, `:73` | effort ladder | raw `--thinking` (`pi/control-args.rs:28-31`) | low | list levels from `get_available_models` and clamp before spawn |
| Model or thinking change mid-chat | new process each time | `set_model` with baseline restore so pi's saved default is not changed `T3pi/adapter.ts:2175`, `:2244-2295` | reconfigures in place | fingerprint forces a cold pi (`server/src/warm/warm-policy.rs:16`) | low | keep CLI flags (they do not touch pi's saved defaults); only switch in place if cold starts hurt |
| Interrupt during compaction | `abort` does not stop it | terminates at once `T3pi/adapter.ts:2633-2650` | `clear_queue` + `abort`, waits `Zpi/mod.rs:844-875` | SIGTERM after the grace (`pi/interrupt.rs:37-56`) | low | fine; skip the grace when `isCompacting` |
| Reconcile across TUI branches | wrong verdict after a rewind | follows leaf `parentId` `T3pi/adapter.ts:1420-1447` | UUID to file map `Zpi/sessions.rs:132` | append order (known gap) | low | walk `parentId` from the last entry |
| Steering and follow-up | not offered | `steer` `T3pi/adapter.ts:2576-2600` | FIFO deliveries with `queue_update` `Zpi/mod.rs:1005` | `steer: false` (`pi/adapter.rs:93`) | low | contract first; then `streamingBehavior: "steer"` |
| Images | not supported | image payloads | inlined with caps `Zpi/mod.rs:1139-1148` | contract has none | low | when the contract has attachments |

## Notes

- Three items need a live check before code: the 2.x shell permission name, when pi first writes its session
  file, and whether a pi run can end without `agent_settled`.
- Two gaps are shared by every adapter and belong in the server: capping huge tool output in events, and
  keeping an agent's last stderr lines for the end error.
