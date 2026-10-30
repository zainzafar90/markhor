# Live checks against the real agent CLIs (2026-10-25)

Zain approved live agent runs for this pass. Report only: no product code changed.

## Setup

- Mac only. Markhor `main` at `a85d332` (schema v24), release build copied to the scratchpad and run as
  `markhor serve --bind 127.0.0.1:7833 --harness claude --harness codex --harness opencode --harness pi`
  with a throwaway data dir and throwaway git folders under the scratchpad (`live/r/`).
- CLIs: Claude Code 2.1.310, codex-cli 0.164.0, OpenCode 2.1.4, pi 1.4.0. Default models, already signed in.
- Driven over the HTTP API with a small script adapted from `compare/markhor-send.mjs`. Approvals: none were
  asked for in this run (all tool calls were `sleep`/`echo`/Read inside the folder).
- `POST /v1/projects/open` refuses folders outside `$HOME` (`path_outside_home`), and the scratchpad is under
  `/private/tmp`. So the two import folders were added as rows in the throwaway DB's `projects` table by hand
  (server stopped). Chats for the other checks use a plain `cwd` with no project.
- Prompts used: **28** of the 60 cap (24 through Markhor, 4 run directly). Two steers were refused by Markhor
  before reaching an agent and are not counted.

## Summary

| Agent | Pass | Fail | Not testable |
|---|---|---|---|
| Claude | 1, 2 (ids, both crash cases), 3, 5, 6, 7, 8 | 4 (see row: CLI refuses a 30 s foreground sleep; background path loses the reply) | none |
| Codex | 1, 2 (ids, crash), 3, 4, 5, 6, 8 | 7 (import blocked by `.DS_Store` bug) | none |
| OpenCode | 1 version, 2 prompt id, 3 | none | 1 turn, 2 crash, 4, 5, 6: the default model is refused upstream on this Mac (stopped after 3 failures) |
| pi | 1 version, 3, 8 (`signed_out`) | none | 1 turn, 2, 4, 5, 6: the default provider returns 401 on this Mac (stopped after 3 failures) |

OpenCode and pi fail the same way when run directly (`opencode run`, `pi -p`) in the same shell, so this is
account or config on this Mac, not Markhor. Markhor showed both errors word for word.

## Claude Code 2.1.310

| # | Check | Expected | Actual | Result | Evidence |
|---|---|---|---|---|---|
| 1 | Basic turn, version | Completed, no upgrade error | Completed, reply "OK" | Pass | `claude --version` = `2.1.310 (Claude Code)`; no "version unknown" warning in the log |
| 2a | Turn id on transcript | Our stream-json `uuid` on the user entry | Transcript user entry `uuid` = run id `01a173c4-3980-76e6-83e3-71b4bcfa71c5` | Pass | `~/.claude/projects/…p-claude/01a173c4-3956-….jsonl` |
| 2b | Crash mid-tool (`sleep 20`), kill -9, restart | Right verdict | Boot sent SIGTERM to the leftover Claude group, then Interrupted, recovery note "prompt found, Claude did not finish the turn", queue paused "recovered after restart" | Pass | log: `leftover agent leader ended after SIGTERM`, `marked dispatch_unknown at boot`, `reconciled … outcome=Interrupted` |
| 2c | Crash, Claude finishes while Markhor is down | Completed | Completed, "prompt found, Claude finished the turn" | Pass (with bugs 4, 5) | log: `leftover agent group already gone`, `outcome=Completed` |
| 3 | Lost session (bogus `resume_session_id`) | Fresh session + notice | Fresh session `01a173cb-9771-…`, notice "The agent's earlier session could not be restored, so this turn started fresh without the earlier context.", reply "OK" | Pass | Claude's own wording (run directly): `No conversation found with session ID: 0badbad0-0000-4000-8000-00000000beef`, which matches `LOST` in `session-lost.rs` |
| 4 | Long tool (`sleep 30`) | Not killed by the watchdog (600 s) | Claude Code itself refuses `sleep 30` in the foreground ("Blocked: sleep 30 followed by: echo done. To wait for a condition…") and moves it to the background. The Markhor run ends Completed after 11 s, while the task still runs. The reply after the task ends is lost (bug 3). A 20 s foreground sleep completes fine. | Fail (bug 3); watchdog not at risk | blocks #11–#14; transcript 15:58:25 `<task-notification>` then Read, then "done" |
| 5 | Steer mid-tool | Same turn, row delivered, reply has BANANA | Row `delivered`, reply "done  BANANA", one run | Pass | Event order: `command.accepted, run.started, run.tool_call, command.accepted (steer), run.tool_result, run.steer_delivered, run.text, run.usage, run.context, run.ended` |
| 6 | Image (64 px solid green PNG) | Sees it | "Green" | Pass | Transcript user content `['image','text']`, media type `image/png` |
| 7 | Import | Lists, imports, resumes the same native session | Listed (`readiness: ready`, title "Imported session", preview null); imported 2 rows; next send answered "OK"; same file grew 458,658 → 494,880 bytes, no new file; `resume_session_id` = native id | Pass | `~/.claude/projects/…imp-claude/ba8e6e6c-5709-4ae3-a16e-e49fcc7ac6a8.jsonl` |
| 8 | Unknown model (`markhor-no-such-model`) | Failed with a clear error | Failed, error "The selected model isn't available.", reason null; the CLI's own message is also stored as an assistant reply (bug 7) | Pass | blocks #9–#11 |

## Codex 0.164.0

| # | Check | Expected | Actual | Result | Evidence |
|---|---|---|---|---|---|
| 1 | Basic turn, version | Completed, no upgrade error | Completed, reply "OK" | Pass | app-server `initialize` userAgent `…/0.164.0 (Mac OS 26.5.1; arm64)` |
| 2a | `clientId` from `thread/read` | Our id on the userMessage | `userMessage.clientId` = run id `01a173c4-39d2-7322-9c99-6167dfdce99e` | Pass | `thread/read {includeTurns: true}` run against a separate app-server |
| 2b | Crash mid-tool, kill -9, restart | Right verdict | The app-server exits when Markhor dies (stdin closed). Result: Interrupted, note "codex turn 01a173c6-b56d-… interrupted", queue paused "recovered after restart" | Pass | log: `leftover agent group already gone`, `outcome=Interrupted` |
| 3 | Lost session | Fresh thread + notice | Fresh thread `01a173cb-9699-…`, the same notice, reply "OK" | Pass | Codex wording: `no rollout found for thread id 0badbad0-0000-4000-8000-00000000dead` (log `codex thread is gone; starting a fresh one`) |
| 4 | Long tool `sleep 30` | Completes | Completed in 37.5 s, output "done" | Pass | blocks #11–#15 |
| 5 | Steer mid-tool | Same turn, delivered, BANANA | Row `delivered`, reply "done BANANA", one run | Pass | Order: `command.accepted, run.started, run.text, run.tool_call, command.accepted (steer), run.steer_delivered, run.tool_result, run.text, run.usage, run.context, run.ended` (delivered is journaled at once, before the tool ends) |
| 6 | Image | Sees it | "Green" | Pass | block #25 `att=1` |
| 7 | Import | Lists and imports the `codex exec` session | Both `GET …/sessions?harness=codex` and the import POST fail: 404 `could not read the session: not a directory` | **Fail (bug 1)** | Native session `rollout-2026-10-25T21-04-37-01a173ce-87ce-….jsonl` exists; `~/.codex/sessions/.DS_Store` breaks the walk |
| 8 | Unknown model | Failed with a clear error | Failed. Error shown is raw JSON: `{"type":"error","status":400,"error":{"type":"invalid_request_error","message":"The 'markhor-no-such-model' model is not supported when using Codex with a ChatGPT account.","code":"model_not_found"}}`, reason null | Pass, wording poor (bug 6) | block #35 |

## OpenCode 2.1.4

| # | Check | Expected | Actual | Result | Evidence |
|---|---|---|---|---|---|
| 1 | Version | No upgrade error | Ready check passed, so `/api/info` gave a version ≥ 2.0.0 (exact value not seen: outside Markhor, `/api/info` needs the server password) | Pass | no `not ready` / upgrade error |
| 1 | Basic turn | Completed | Failed: `Upstream request failed: This Go model trains on request data. Allow paid endpoints that train on request data in your workspace's Privacy settings to use it.` (default model `iceman-contributor-free`). Same with `opencode run` directly. | Not testable | 3 failures (2 in Markhor, 1 direct), so the agent was stopped |
| 2a | Client prompt id | OpenCode keeps our id | User message stored as `msg_173cb9567001rHPfuYhE8Rbulh`; the `173cb9567001` prefix is `prompt_message_id(run 01a173cb-9567-…)` | Pass | OpenCode `opencode.db` `session_message` (read-only) |
| 3 | Lost session | Fresh session + notice | Log `opencode lost the session; starting fresh session=ses_0bogus0markhor0live0check0`, notice shown, new id `ses_e8c34648cffed7SvOuXzYaaAYh` stored. The turn then failed on the model. | Pass | blocks #5–#7 |
| 8 | Error class | Classified when it can be | Failed, reason null (the account-setting error has no class) | Pass (no class exists) | |
| 2b, 4, 5, 6 | Crash, long tool, steer, image | | Not run: no working model | Not testable | |

## pi 1.4.0

| # | Check | Expected | Actual | Result | Evidence |
|---|---|---|---|---|---|
| 1 | Version | No upgrade error | `pi --version` = `1.4.0`; no upgrade or "version unknown" message | Pass | |
| 1 | Basic turn | Completed | Failed: `401: {"message":"Incorrect API key provided","type":"incorrect_api_key_error"}`. Same with `pi -p --no-session` directly. | Not testable | 3 failures (2 in Markhor, 1 direct), so the agent was stopped |
| 3 | Lost session | Fresh session + notice | Notice shown. pi created a session file under the bogus id itself (`--session-id` creates when missing); Markhor keeps the bogus id as the resume id | Pass | `~/.pi/agent/sessions/…p-pi--/2026-10-25T16-01-24-865Z_0badbad0-….jsonl` |
| 8 | Error class | `signed_out` for a bad key | `reason: signed_out` | Pass | log `reason: Some(SignedOut)` |
| 2, 4, 5, 6 | Turn match by text, crash, long tool, steer, image | | Not run: no working provider | Not testable | |

## Steer guards seen on the way

- Steer with an old run id: 409 `run_mismatch` "expected_run_id is not the active run; nothing was stored".
- Steer after the turn ended: 409 `run_mismatch` "the turn this steer was for has ended; nothing was stored".

## Real bugs found

1. **P1: Codex import fails on any Mac with a Finder `.DS_Store` in `~/.codex/sessions`.**
   `crates/adapter-codex/src/session-walk.rs:16-20`: `sorted_dir` lists every entry, and `rollouts` (line 38)
   calls `read_dir` on each "year" entry, files included. On a file, `read_dir` returns ENOTDIR, which is not
   ignored. So listing and importing (`find_rollout`, `session-read.rs:11`) both fail with
   `could not read the session: not a directory`. This Mac has `~/.codex/sessions/.DS_Store` and
   `~/.codex/sessions/2026/.DS_Store`. Fix: skip entries that are not folders.
2. **P2: `opencode serve` is left running after a server crash and never cleaned up.** OpenCode keeps one
   shared server across runs (`ServerSlot`, `crates/adapter-opencode/src/server.rs:66`). Markhor records its
   process group under the run that started it, deletes that record when the run ends
   (`crates/server/src/run/run-record.rs:138`), and boot cleanup only looks at runs still dispatching or
   running (`crates/server/src/process/process-record.rs:77`). After kill -9, `opencode serve` (pid 2895, later
   9866) stayed alive under PPID 1. Neither the restart nor a later graceful shutdown stopped it; I killed both
   by hand.
3. **P2: Claude's own follow-up turn is lost while the process is parked.** When Claude puts a Bash command in
   the background, Markhor ends the run on `result` and parks the process. When the task ends, Claude starts a
   turn by itself (`<task-notification>`), runs a tool (Read) and replies "done". `observe_parked`
   (`crates/adapter-claude/src/parked-agent.rs:148-160`) only records that the process is busy and drops the
   frames, so that reply and tool call never show in the chat. Seen twice. Claude now backgrounds `sleep 30`
   by its own rule and sometimes `sleep 20` too, so ordinary "wait then report" requests hit this.
4. **P2: The recovered Claude reply repeats and joins text.** `crates/adapter-claude/src/verdict.rs:122`
   (`text.push_str(part)`) joins every assistant text since the prompt with no separator, including text that
   was already streamed before the crash. The chat showed "OK" (live) and then a recovered block "OKdone".
5. **P3: Tool rows stay open after recovery.** Reconcile writes only the text and the run end
   (`crates/server/src/run/run-reconcile-apply.rs:52-60`). The Bash row recorded before the crash keeps no
   output and `is_error: null` after the run is Completed or Interrupted.
6. **P3: Codex errors can show as raw JSON.** `crates/adapter-codex/src/normalize-errors.rs:42` uses
   `/error/message` as is. For an unknown model, that field holds the upstream JSON body (see the Codex table, row 8).
7. **P3: Claude CLI error text shows as an agent reply.** For an unknown model the CLI's own message ("…Run
   --model to pick a different model.") is stored as an `assistant_text` block. The advice does not fit Markhor.
8. **P3: Warning noise on normal ends.** `signal to claude/pi group failed signal=9 error=Operation not
   permitted` is logged at WARN when a group ends normally or on a lost-session fresh start (macOS returns EPERM
   for a group with only a zombie left). `crates/adapter-claude/src/group.rs:40`, `crates/adapter-pi/src/group.rs:151`.
9. **P3 (likely): The Claude import list shows no preview and a generic title** ("Imported session") for a
   `claude -p` session whose first prompt is plain text.

Observation, not a bug: on restart, Markhor stops a Claude leftover that is still working (case 2b), so a turn
that would have finished ends Interrupted. The verdict is right, but the work is lost.

## Not tested

- OpenCode and pi: real turns, crash recovery, long tool, steer, image, and pi's match-by-text. Their default
  model or provider fails on this Mac (account or config; both fail the same way when run directly).
- Codex import resume: blocked by bug 1. Fixing it would mean deleting a file outside the scratchpad, which is
  not allowed.
- Claude 30 s foreground tool: Claude Code refuses it. I did not chain shorter sleeps to get around that.
- Claude `priority: "now"` steer (only the default steer was sent), Claude `terminal_reason` /
  `api_error_status` values, Codex `willRetry` / `codexErrorInfo` on a real retry, OpenCode retry events, pi
  `auto_retry_start`: these need rate or usage errors, which were out of scope.
- The OpenCode version number itself: Markhor does not log it, and `/api/info` needs the server password.

## Agent session files this run created (left in place)

- Claude: `~/.claude/projects/-private-tmp-claude-501--Users-zainzafar-projects-fun-markhor-93f03fe6-ba43-4def-baa1-8ad45b9b6b6e-scratchpad-live-r-projects-p-claude/`
  (`01a173c4-3956-77cc-9fac-60d1f65625e4.jsonl`, `01a173ca-6750-73b3-a35c-a88ca276d767.jsonl`,
  `01a173cb-9771-72f5-a0e1-e2ef0e4217b4.jsonl`, `memory/`) and
  `~/.claude/projects/-private-tmp-claude-501--Users-zainzafar-projects-fun-markhor-93f03fe6-ba43-4def-baa1-8ad45b9b6b6e-scratchpad-live-r-projects-imp-claude/`
  (`ba8e6e6c-5709-4ae3-a16e-e49fcc7ac6a8.jsonl`, `memory/`).
- Codex: `~/.codex/sessions/2026/10/25/rollout-2026-10-25T20-53-22-01a173c4-3a4f-7153-a4fa-ef666bfdefea.jsonl`,
  `rollout-2026-10-25T21-01-24-01a173cb-9699-7f83-80e3-7358cc1bd4a7.jsonl`,
  `rollout-2026-10-25T21-04-37-01a173ce-87ce-7e02-8597-aa7b0462733b.jsonl`.
- OpenCode: sessions `ses_e8c3bc443ffe8MmMDI5EGBhgSO`, `ses_e8c34648cffed7SvOuXzYaaAYh` (p-opencode) and
  `ses_e8c3ad21dffeL2NPPNXBgaQ2Rv` (direct run) in `~/.local/share/opencode/opencode.db`.
- pi: `~/.pi/agent/sessions/--private-tmp-claude-501--Users-zainzafar-projects-fun-markhor-93f03fe6-ba43-4def-baa1-8ad45b9b6b6e-scratchpad-live-r-projects-p-pi--/`
  (`2026-10-25T15-53-22-706Z_01a173c4-3a5a-70e7-b77a-3027ea449a42.jsonl`,
  `2026-10-25T16-01-24-865Z_0badbad0-0000-4000-8000-00000000dead.jsonl`).
- Claude Code also wrote background-task output files under `/private/tmp/claude-501/` for the two backgrounded sleeps.

The Markhor server and every agent process it started are stopped, including the two leftover `opencode serve`
processes from bug 2.
