# Claude adapter corner cases: Markhor vs T3 Code vs Zeron

Date: 2026-10-25. Read-only audit. Markhor at `997971d`, T3 Code at `e9d61252`, Zeron at `4443e6b`.
Lower-severity cases and parity notes are in `2026-10-25-claude-adapter-corner-cases-appendix.md`.

## How to read this

Each row: what happens, how T3 and Zeron handle it (file:line), Markhor's state, severity for a user, and a design note for Markhor.

Short paths:

- **CA**: T3 `apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`. **CP**: T3 `apps/server/src/provider/ClaudeProvider.ts`. T3 drives the CLI through `@anthropic-ai/claude-agent-sdk`, so the SDK absorbs some stdio cases.
- **ZM / ZN / ZW / ZR**: Zeron `crates/harness/src/claude/{mod,normalize,wire,refresh_lock}.rs`. **ZS**: `crates/engine/src/sessions.rs`. **ZO**: `crates/harness/src/process/owned.rs`. **ZL**: `crates/harness/src/lossy_lines.rs`.
- Markhor paths are under `crates/adapter-claude/src/` unless they start with `server/` (= `crates/server/src/`).

Caveat: these findings come from reading code, not from running the live CLI. Rows marked "verify" depend on how the CLI behaves at runtime, so a fake-CLI test or a live run should confirm them before any fix.

## Top 10 high-severity gaps

1. **Wake turns get into the next warm turn (G1).** A parked process whose background task finishes starts its own turn. Nothing reads that output, so the user's next turn picks up the wake turn's text and `result` and ends early. The real reply then shows up one turn late.
2. **Reconcile matches the wrong prompt text (P1).** After a crash, Markhor looks for the receipt text. But the agent was sent the edited text or the text with reference lines in front. So a turn that really ran is marked "never reached the agent", and the user sends it again.
3. **The silence watchdog kills long tools (E4).** Ten minutes of stdout silence fails the turn and kills the process group. Neither reference does this. (verify)
4. **A lost session blocks the chat for good (D1).** If `--resume` hits "No conversation found" (moved repo, wiped `~/.claude`, other config dir), every later turn fails the same way.
5. **A result line that won't parse never ends the turn (C1).** This can be a lone surrogate escape or an explicit `null` in `errors`/`usage`. Markhor skips the line, so the turn waits for EOF or the 600s watchdog.
6. **`terminal_reason` and `api_error_status` are ignored (B2).** 429, 529 and "context full" results can show as Completed. Aborted results also show as Completed.
7. **A cold turn kills background work (G2).** After `result`, stdin is closed, then SIGTERM and SIGKILL follow within 7s. Background Bash, Monitors and background agents die without a word.
8. **Plan mode drifts on warm reuse (F1).** `ExitPlanMode` goes through as a generic JSON approval. Once approved, the warm process leaves plan mode, but the fingerprint still says plan.
9. **Startup failures are opaque (A1 + B1).** Markhor does no CLI version check and never surfaces stderr. A missing flag, a bad settings file or a sign-in error becomes "agent exited without output".
10. **Full access is refused at startup (F3).** Managed `disableBypassPermissionsMode`, or running as root on the VPS hub (verify), makes the CLI exit. Markhor shows nothing useful.

## A. CLI versions and feature detection

| # | Case | T3 | Zeron | Markhor | Sev | Best approach for Markhor |
|---|---|---|---|---|---|---|
| A1 | Flags hard-wired to 2.1.310 (`--permission-mode auto`, `--effort`, `--allow-dangerously-skip-permissions`, `--model default`, `Agent` tool name). On an older or newer CLI, the CLI prints usage on stderr and exits. | `--version` probe, per-version model gating, upgrade message: CP:491-560 | Remote/built-in list of broken CLI ranges: `engine/src/harness_updates/compatibility.rs:1-26`. `initialize` probe for commands and models: ZM:414-560 | Missing: `launch.rs:55-96`, `control-args.rs:19-40` | high | Read `claude --version` once per binary path+mtime and keep a small table of minimum versions per flag. Fail before spawning with "update Claude Code to ≥ X" instead of spawning blind. |
| A2 | Resume returns a different session id (older CLIs copied history into a new id). | SDK handles it | Takes the id from init, no check: ZN:609-620 | Rejects the turn: `normalize.rs:92-104` | med | Keep the strict check, but name the CLI version in the error. Or accept a new UUID on resume and record it. |

## B. Auth, rate limits, API errors

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| B1 | The CLI exits with its reason only on stderr: bad flag, not signed in on some paths, invalid `--settings`, root refusing bypass. | SDK process error; stderr dropped (`stdio ignore`): CA:339 | Rolling stderr tail with secrets redacted, joined to the exit status: ZM:855, 1590-1615; `harness/src/lib.rs:575-588` | stderr only logged at debug: `agent-process.rs:99-113`. Error is "agent exited mid-turn/without output": `ending.rs:30-50` | high | Keep the last ~4 KB of stderr in a ring buffer, redact tokens, and append it to the error text for Failed/Unknown. |
| B2 | A `result` with `subtype:"success"` that is really a failure (`api_error_status` 429/529/403, `terminal_reason` = `prompt_too_long`/`blocking_limit`/`api_error`/…), or an abort (`aborted_streaming`/`aborted_tools`). | `terminalStatusFromResult`, `terminalResultError`, `providerFailureFromResult`: CA:3018-3086, 3195-3263 | `aborted`, `api_failure` with plain wording: ZN:92-146 | Only `is_error`/`subtype` are read: `failure.rs:36-38`. `ResultFrame` has no such fields: `wire.rs:115-133` | high | Add the two fields. Map them to Failed with a class (usage limit, overloaded, context full, auth, permission) and a retryable flag. Map aborts to Interrupted. |
| B3 | `rate_limit_event` with `status:"rejected"` (overage may still allow use). A blocked turn should say when the limit resets. | Tracks rejected windows per turn and checks overage, "paused until … resets in 2h": CA:7508-7560, 8613-8660, 3381-3410 | Overage-carried rejection is not an error: ZN test 1096 | Records windows only: `rate-limit.rs:15-39`. Static failure text: `failure.rs:10` | med | Remember rejected windows during the turn. When the turn fails, put the latest reset time in the error. Let the queue hold the next message until the reset. |
| B4 | Signed out / `authentication_failed`, 403 that sign-in can't fix, custom `ANTHROPIC_BASE_URL`. | Signed-out hint that names the config dir: CA:7776-7781. 403 uses the CLI's own text: CA:8623. Auth probe that skips custom endpoints: CP:560-620 | Static mapping: ZN:13-24 | Static mapping: `failure.rs:5-21` | med | Add the config dir to the hint (`CLAUDE_CONFIG_DIR` vs `~/.claude`). Keep 403 separate from "sign in again". |
| B6 | Killing the CLI during an OAuth token refresh. The refresh token is single-use, so the user is signed out. | None | Waits out `<config>/.oauth_refresh.lock` (max 40s) before any signal or EOF: ZR:1-60; ZM:1153, 1525-1528, 1624 | SIGTERM/SIGKILL right away: `escalation.rs:22-34`, `agent-process.rs:79-97`, `group.rs:45-50` (Drop) | high | Before sending a signal, check whether the lock dir's mtime is under 20s old, and wait up to 40s if so. This applies to release, eviction and interrupt. |

## C. stdin/stdout

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| C1 | A frame serde rejects: a lone `\uD83D` (text cut through an emoji), or `null` where a field is usually present (`"errors":null`, `"usage":null`, init `"model":null`). | JS parser accepts it | Fixes surrogates, strips nulls, and a `result` that still won't parse still ends the turn: ZW:276-283, 320-338, 406-420 | The line is skipped (`drive.rs:142-148`). Non-`Option` fields: `wire.rs:25, 124-126`. A lost `result` hangs the turn | high | Fix up the line before parsing it as typed. If the top-level type is `result`, always end the turn, as Failed when unreadable. |
| C2 | Invalid UTF-8 on a pipe. | SDK | Lossy line reader: ZL:1-48 | stderr drain returns on the first bad byte (`agent-process.rs:99-113`), so the CLI's next stderr write hits a closed pipe. On stdout the turn ends as NoResult (`drive.rs:108-112`) | med | Read with `read_until(b'\n')` and `from_utf8_lossy`. Keep draining stderr until EOF. |

## D. Sessions, resume, fork

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| D1 | `--resume` of a session the CLI can't find ("No conversation found": repo moved, cwd changed, history wiped, other config dir). It arrives as a `result` error, or only on stderr in older CLIs. | Resumes at a head message; no fallback found | Restarts fresh once, replays stdin, shows "previous session could not be restored": ZM:142-150, 1150-1195, 1207-1220, 1395-1402. Narrow matcher: ZS:2974. Resumes only from the same cwd: ZS:64-75 | Missing. Every later turn fails again: `launch.rs:77-84` | high | Spot that error before init. Clear `resume_session_id`, start a new session id, and add a visible "context lost" note. Optionally pass a short summary as the first prompt. |
| D2 | `--session-id` reused after the CLI already wrote that transcript (init lost, server crash, init-timeout kill), so the CLI says "already in use". | Resumes whenever a persisted turn exists. Marks a session opened only after a successful open: CA:9332-9338, 9390-9398 | Same id is reused | Resume depends only on `resume_session_id`, set at SessionStarted: `server/queue/queue-claim.rs:87-88`, `server/run/run-record.rs:80` | med | Before a non-resume spawn, look for `<id>.jsonl` (`find_session_file`, `transcript.rs:82`). If it exists, use `--resume`. |

## E. Interrupt, timeouts

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| E4 | No stdout for 600s while a long foreground tool runs (Bash near its 10-min cap, a slow MCP tool, a blocking hook). (verify whether 2.1.310 sends progress frames) | No silence kill | No silence kill; empty reasoning deltas only as UI heartbeats: ZN:553-592 | Watchdog fails the turn and kills the group: `adapter.rs:37`, `drive.rs:124-126, 166-188` | high | Pause the watchdog while any top-level `tool_use` has no `tool_result`, as it already does for approvals. Keep a generous cap only for "nothing open and nothing heard". |
| E5 | No init within 30s of spawn: slow MCP connects (the CLI waits up to 30s per server), `apiKeyHelper`, SessionStart hooks, loading a large resumed transcript, a cold start behind Bedrock. | MCP registration gets 90s: CA:303-304 | Probe 25s; no init deadline for runs: ZM:559-561 | Turn marked Unknown/Failed and killed: `adapter.rs:36`, `drive.rs:174-180` | high | Start the clock when the prompt is written. Raise it to around 120s, and reset it on any stdout or stderr line. |
| E1 | Interrupt always tears the process down, which also stops background work and loses warm. | `interrupt` then close, 10s fallback: CA:9784-9840 | In-place stop with `cancel_queued` and `perTaskStopAffordance` spares background agents: ZM:1464-1490, ZW:563-605 | TERM after 5s, KILL after 2s more: `drive/signals.rs:12-31`, `escalation.rs` | low | Fine for now. Revisit when steering lands. |

## F. Permissions, plan mode

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| F1 | `ExitPlanMode` asks for permission: the plan text sits in `input.plan`. Allowing it switches the live CLI out of plan mode. The model can also call `EnterPlanMode` by itself. | Captures the plan, denies with "wait for the user", restores plan mode on reuse, follows `permissionMode` from init/status frames: CA:8993-9011, 9283-9298, 9436-9441 | Allows everything | Generic approval with the plan as clipped JSON (`summary.rs:7-13`). Warm fingerprint still says plan (`server/warm/warm-policy.rs:16-35`) | high | Special-case `ExitPlanMode`: show the plan as markdown and ask "implement?". Record the mode the CLI reports. Don't reuse a warm process whose live mode differs from the fingerprint. |
| F3 | Bypass or auto not allowed: managed `disableBypassPermissionsMode` / `disableAutoMode`, root user (verify). | Reads settings and downgrades bypass → auto → default: CA:2127-2219 | None | Sends the flags blindly: `control-args.rs:27-31`. The CLI exits with stderr only | high | Check managed settings and `getuid()==0` before spawning. Either downgrade with a visible note or fail with a clear reason. |

## G. Background tasks and subagents

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| G1 | When background Bash, a Monitor or a background agent finishes after `result`, the CLI starts its own wake turn (init + text + `result`) on stdout. | Buffers wake frames, runs native wake turns, recognises results that belong to other turns by prompt uuid: CA:4187-4260, 7140-7280, 3148-3160, 8800-8860 | Passes wake init/result through to the engine's parked-session path: ZM:17-22, 1255-1257; ZS:4355-4370 | Parked process stdout is unread (`turn.rs:75-85`). The next turn's `Normalizer` takes the wake frames as its own | high | Keep a reader task on every parked process. Send a wake turn to the server as its own run, or at least drain it and drop it with a log. Send each prompt with a `uuid` and end a turn only on its own result. |
| G2 | A cold turn ends while background work is still running. | Won't replace a process that has live background work: CA:9303-9310 | Keeps the runtime and reports `background_tasks_changed`: ZM:1251-1253 | stdin is closed, then TERM/KILL within 7s: `turn.rs:94-100`, `agent-process.rs:79-97`. Usage is only marked ChildrenUnknown (`usage.rs:66-72`) | high | Track `task_started`/`task_notification`/`background_tasks_changed`. When tasks are live at `result`, park the process whatever the warm setting, and tell the user, or ask before killing. |
| G3 | Subagent frames (`parent_tool_use_id`) and `task_notification` are dropped, so subagent progress and failures stay hidden. | Full subagent lifecycle | Tags them as subagent events and closes them from `task_notification`: ZN:492-551 | Dropped: `normalize.rs:114, 144`, `content.rs:23` | med | Turn the frames into a sub-feed keyed by `parent_tool_use_id`. Close it from `task_notification`. |

## J/K/L. Models, prompt shape, environment

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| J1 | Newer models stream no readable thinking unless a summary is requested. | `thinking-display: summarized`: CA:1352-1356, 1409-1416 | `--thinking-display summarized`: ZM:284-287 | Not passed: `launch.rs:60-71` | med | Add the flag behind the version check (A1). |
| K2 | First-turn reference lines go in front of the user's text, so `/skill args` no longer starts the message and the skill never expands. | Keeps the command as the last text block: CA:1858-1885 | Ultrathink prefix skips commands: `claude/catalog.rs:15-24` | `server/dispatch/turn-references.rs:25-29` | med | Don't add the prefix when the text starts with `/`. Send it as a separate earlier text block instead. |
| L1 | Inherited Claude session markers make the child think it is nested: socket, session id, effort. | SDK env | Strips 12 markers: ZO:21-34 | Strips 4: `launch.rs:18-23` | med | Add `CLAUDE_CODE_SESSION_ID`, `CLAUDE_CODE_CHILD_SESSION`, `CLAUDE_CODE_SESSION_ATTENDED`, `CLAUDE_CODE_MESSAGING_SOCKET`, `CLAUDE_CODE_MESSAGING_TOKEN`, `CLAUDE_CODE_EXECPATH`, `CLAUDE_PID`, `CLAUDE_EFFORT`. |

## P. Crash recovery from history

| # | Case | T3 | Zeron | Markhor | Sev | Best approach |
|---|---|---|---|---|---|---|
| P1 | Reconcile searches for `receipts.text`, but the agent got `COALESCE(edited_text, text)` and, on the first turn, reference lines in front. | Matches by prompt uuid. "Use fresh uuids… Claude skips previously recorded prompts": CA:9484 | Restores state from the native transcript: ZN:347-470 | `server/run/run-reconcile-pending.rs:61` vs `server/queue/queue-claim.rs:56` and `turn-references.rs:25-29`. Then `NotStarted` becomes Failed: `server/run/run-reconcile-apply.rs:28-33` | high | Store the exact text sent (or better, a per-turn `uuid` sent on the user line) in `run_dispatches`, and match on that. |
| P2 | Exact-text match is fragile: slash commands are stored as command meta lines, duplicates come out "ambiguous", content blocks get joined. | uuid | Transcript parse | `verdict.rs:20-32` | med | Same fix as P1: match by uuid. |
