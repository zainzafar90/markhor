# Codex adapter corner cases: Markhor vs T3 Code and Zeron

Date: 2026-10-25. Read-only audit. Markhor `997971d`, T3 Code `e9d61252`, Zeron (comet) `4443e6b`.

Question: which Codex app-server corner cases do T3 Code or Zeron handle in code that Markhor's
`crates/adapter-codex` does not, or handles differently? The references are data, not designs
to copy; every "approach" note is a Markhor-shaped suggestion.

Low-severity cases, things Markhor already does as well or better, and open questions are in
[the appendix](2026-10-25-codex-adapter-corner-cases-appendix.md).

## Path shorthands

| Tag | Path |
| --- | --- |
| `A2` | `~/explore/t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts` |
| `CP` | `~/explore/t3code/apps/server/src/provider/CodexProvider.ts` |
| `PR` | `~/explore/t3code/packages/effect-codex-app-server/src/protocol.ts` |
| `TS` | `~/explore/t3code/apps/server/src/orchestration-v2/ProviderTurnStartService.ts` |
| `ZM` | `~/explore/comet/crates/harness/src/codex/mod.rs` |
| `ZN` | `~/explore/comet/crates/harness/src/codex/normalize.rs` |
| `ZS` | `~/explore/comet/crates/engine/src/sessions.rs` |
| bare | Markhor, relative to `crates/adapter-codex/src/` |
| `srv/` | Markhor, relative to `crates/server/src/` |

## Top 10 high-severity gaps

1. **A failed `thread/resume` dead-ends the chat.** No unarchive, no fresh-thread fallback, and
   `resume_session_id` is never cleared, so every later message fails the same way.
2. **Crash recovery gives wrong verdicts.** Reconcile matches the stored user text, but a first
   turn with references sent a prefixed text and `/compact` sends no user message, so a turn that
   ran is recorded as "never reached the agent". A bare "not found" also counts as not started.
3. **A parked warm process is never read.** Its stdout pipe fills while parked (background
   command output, usage, limit updates), and the backlog is replayed into the next turn, which
   also routes `turn/completed` by thread only, not by turn id.
4. **No reasoning summaries.** `turn/start` omits `summary`, so many models think silently.
5. **`error` notifications are dropped.** No usage-limit or sign-in classification, no
   "retrying 2/5" progress, no reset time in the message.
6. **No version or capability check.** Markhor assumes 0.164 behaviour (`--disable multi_agent_v2`,
   permissions approvals, `approvalsReviewer`) and never reads the version `initialize` returns.
7. **stderr handling can hurt the process and hides crash causes.** A non-UTF-8 stderr byte ends
   the drain task (the pipe closes under Codex). Crash errors carry no stderr tail. No retry when
   the app-server dies before `initialize`.
8. **Every cold resume pulls the whole thread history.** No `excludeTurns`, and the line reader
   has no size cap, so long chats cost memory and can exceed the 30 s handshake.
9. **An early interrupt is lost and becomes a kill.** `turn/interrupt` is sent on the
   `turn/start` reply, before `turn/started`. Codex answers "no active turn", Markhor ignores the
   error, and the turn ends by SIGTERM/SIGKILL, which can leave a torn rollout, and then gap 1.
10. **Effort cannot go back to Default.** An omitted `effort` keeps the persisted one, so the UI
    shows Default while Codex keeps running the old effort.

## Cases

Columns: what happens; T3; Zeron; Markhor state; severity; approach for Markhor.

### Handshake, versions, process lifecycle

| Case | What happens | T3 | Zeron | Markhor | Sev | Approach |
| --- | --- | --- | --- | --- | --- | --- |
| Version gate | Old CLI speaks a different wire; fails mid-run with odd errors | version from `userAgent` `CP:521-522`; pinned managed install `provider/CodexInstallation.ts:57` | `MIN_CODEX_VERSION` 0.146 with clear "update" error `ZM:904-921`, checked per binary `ZM:806-818` | missing; `initialize` result ignored `session.rs:112-120` | high | Parse `userAgent` from the reply already received; one `MIN_CODEX` const; typed `AdapterError::Unsupported` with the upgrade command |
| Launch flags on unknown features | `--disable multi_agent_v2` may be refused by a CLI that lacks the feature (unverified) | n/a | turns features off via `config` overrides on `thread/start` `ZM:1295-1310` | CLI flags `launch.rs:18-34` | med | Move to `thread/start` `config` keys, which tolerate unknown names; keep flags only if live-checked |
| Capabilities and opt-outs | High-volume notifications nobody reads still get parsed | `experimentalApi`, opt out `turn/diff/updated` `A2:230-233` | opts out diff and both `outputDelta`s, retries `initialize` without opt-outs if refused `ZM:894-898`, `ZM:1358-1368` | `experimentalApi:false`, no opt-outs `wire.rs:96-103` | med | Opt out `turn/diff/updated` and `item/*/outputDelta`; on a refused `initialize`, retry once without the list |
| Died before `initialize` | First launch on a cold machine can die (installer, disk) | n/a | relaunch 3x at 1/3/8 s `ZM:885-889`, `ZM:1367-1410` | fails at once `drive.rs:127`, `ending.rs:55-57` | med | One or two relaunches only when stdout closed before the `initialize` reply |
| Crash message | A killed or crashed app-server gives no cause | exit code via termination grace `PR:449-461` | stderr tail + exit status in the error `ZM:941-972`, mid-turn EOF `ZM:2318-2333` | "agent exited mid-turn" only `ending.rs:50-66`; stderr at debug `turn.rs:175-189` | high | Ring buffer of the last ~20 stderr lines; add it plus exit status to `end_without_result` |
| Non-UTF-8 output | `tokio Lines` errors on a bad byte; drain stops, pipe closes, Codex may get EPIPE | n/a (Node decode) | lossy line reader `crates/harness/src/lossy_lines.rs:1-12` | stderr `turn.rs:175-189` and stdout `codex-live.rs:17` use `Lines` | high | Byte reader with `String::from_utf8_lossy` per line for stderr; stdout may stay strict but log the bad line |
| Huge JSON line | One giant message (history, big tool output) is buffered whole | 128 MB cap per message `PR:20`, `PR:417-423` | n/a | unbounded `codex-live.rs:17` | med | Cap line bytes (e.g. 64 MB); over the cap is a typed failure, not OOM |
| JSON-RPC error detail | Code and `data` explain the failure ("thread not found:", -32600) | keeps `code`/`data` `packages/effect-codex-app-server/src/errors.ts:288-302` | message + code + data `crates/harness/src/jsonrpc.rs:308-327` | message only `wire.rs:55-67` | med | Keep `code` in the outcome; match on code first, text second |
| Server-request flood | A broken MCP server floods requests | 32 active cap, -32001 overloaded `PR:312-322` | 32 slots `ZM:2348` | unbounded `approval_pending.rs:114` | low | Cap pending at 32; refuse the rest with -32001 |

### Auth, accounts, limits

| Case | What happens | T3 | Zeron | Markhor | Sev | Approach |
| --- | --- | --- | --- | --- | --- | --- |
| Not signed in | `account/read` says `requiresOpenaiAuth` with no account | "Run `codex login`" status `CP:525-532`, `CP:670-675` | n/a in probe; turn-time 401 mapped (below) | not read; probe and turns fail generically `app-server-probe.rs:128-138` | med | Read `requiresOpenaiAuth` in the limits probe and turn it into a typed "signed out" answer |
| 401 / expired login mid-turn | Turn fails with `unauthorized` or `httpStatusCode: 401` | managed ChatGPT refresh, typed expiry `provider/CodexChatGptAuth.ts:405-420` | fixed "run codex login" text `ZN:124-158` | raw `turn.error.message` `normalize.rs:113-117` | high | Classify `codexErrorInfo` into a typed end reason (`SignedOut`, `UsageLimit`, `RateLimit`, `Other`) so the UI can offer the right action |
| Usage / rate limit hit | `usageLimitExceeded`, `rateLimitExceeded`, retries exhausted on 429 | `codexUsageLimitError` `A2:1116-1131`, class `usage_limit` `A2:4532-4555` | message with reset time from merged snapshot `ZN:160-213` | not classified | high | Same typed reason; reset time from the last `LimitsObserved` window at 100% |
| `error` with `willRetry` | Codex is reconnecting; minutes of silence otherwise | retry item with attempt/max `A2:4556-4610` | logged as progress, not an outcome `ZM:2075-2092` | ignored `normalize.rs:119-123` | med | Emit a status event ("Codex is retrying 2/5"); keep the last final error for the end |
| API-key account | ChatGPT rate limits do not exist | usage "unsupported" `CP:782-784` | n/a | `account/rateLimits/read` error fails the whole probe `app-server-probe.rs:128-138` | med | Branch on `account.type`; API key returns "no plan limits", not a failure |
| Multiple accounts | One `CODEX_HOME` per login | shadow homes, private `auth.json`, shared sessions `provider/Drivers/CodexHomeLayout.ts:18-66`; UI `apps/web/src/components/settings/AddCodexAccountDialog.tsx:93` | managed `CODEX_HOME` via env `ZM:838-841` | single default home | low | Later: per-account `CODEX_HOME` with shared `sessions/` so threads still resume |
| Login changed while warm | Parked process keeps the old identity | shared server re-reads auth | replaces parked session on credential change `ZS:1130-1150` | fingerprint has no auth `srv/warm/warm-policy.rs:16` | med | Put an auth identity (account id from `account/read`, or `auth.json` mtime) in the fingerprint |

### Threads, resume, recovery

| Case | What happens | T3 | Zeron | Markhor | Sev | Approach |
| --- | --- | --- | --- | --- | --- | --- |
| Archived thread | `thread/resume` says "session ... is archived" | `thread/unarchive` then retry `A2:6666-6680` | same `ZM:1026-1046` | turn fails `session.rs:107` | high | Unarchive once and retry, inside the session state machine |
| Missing or corrupt rollout | "no rollout", "thread not found", "failed to read thread ... parse" | resume error -> fresh thread + summary handoff `TS:748-800` | allowlist of unrecoverable causes `ZM:974-1023`; fresh thread + visible notice `ZM:1486-1500` | Reject; chat stuck since `resume_session_id` only set on start `srv/run/run-record.rs:80` | high | Classify (code + message, never bare "not found"); on unrecoverable start fresh, emit a notice, record the new id; optional summary from Markhor's own history |
| Resume payload size | Resume returns every turn and item | `excludeTurns: true` `A2:6651-6654` | full (rebuilds sub-agent ownership) `ZM:1513` | full `wire.rs:114-126` | high | Send `excludeTurns: true`; Markhor never reads the turns |
| Reconcile prompt match | Stored text vs sent text differ | n/a (restart continuation, below) | n/a | references prefix on first turns `srv/dispatch/turn-references.rs:25-29` vs `r.text` `srv/run/run-reconcile-pending.rs:59-69`; exact match `reconcile_history.rs:91-97` | high | Store the exact sent text (or a hash) on `run_dispatches`; match that |
| Reconcile of `/compact` | Compaction turn has no userMessage | n/a | n/a | always "not started" -> Failed `reconcile_history.rs:45-50`, `srv/run/run-reconcile-apply.rs:28-32` | high | For compact runs look for a `contextCompaction` item in a turn started after dispatch |
| "not found" means gone | I/O "entity not found" also says it | code `-32600` + "thread not found:" `A2:2324-2327` | bare "not found" is not proof `ZM:974-990` | substring match `reconcile_history.rs:53-64` | med | Same classifier as resume; else `Unknown` |
| Restart mid-turn | Server died with a turn in flight | auto "Continue where you left off", max 3 per 5 min `orchestration-v2/RestartContinuation.ts:31-33` | resume pickup `ZS:1632-1640` | reconcile verdict only (good), no continuation | low | Keep reconcile; optionally offer a one-click "continue" on Interrupted |

### Turns, controls, interrupt, steer

| Case | What happens | T3 | Zeron | Markhor | Sev | Approach |
| --- | --- | --- | --- | --- | --- | --- |
| Reasoning summaries | Omitted `summary` can default to none; no reasoning stream | `summary: "detailed"` every turn `A2:805-806` | `summary: "auto"` `ZM:1561-1566` | missing `wire.rs:128-142` | high | Send `summary: "auto"` on `turn/start` |
| Effort back to Default | Omitted param keeps the persisted value | always sends selection; default effort override `A2:750-752` | documents the limit, replaces the process `ZM:650-660` | `turn-policy.rs:28-30` sends effort only when set | high | When effort is None, send the model's `defaultReasoningEffort` from `model/list` (Markhor already pages it for model reset) |
| Interrupt before `turn/started` | Codex: "no active turn to interrupt" (live 0.159.3) | waits for `turn/started` up to 10 s `A2:7090-7104` | `announced` flag, `stop_when_announced` `ZM:1070-1138`, `ZM:2198-2210` | sends on the reply `session.rs:127-131`, `messages.rs:113-122`; reply ignored `session.rs:99-103` | high | Send only after `turn/started`; read the interrupt reply; escalate only after a refused or silent interrupt |
| Stale `turn/completed` | A completion for another turn ends the current one | routed by `turn.id` `A2:6138-6145` | `TurnRouter::settles` `ZM:1884-1895` | thread check only `normalize.rs:57`, `normalize.rs:102-118` | high (with warm) | Keep the turn id from `turn/started`; ignore completions for other ids |
| Steer (`turn/steer`) | Send into a running turn | `expectedTurnId` `A2:6797-6820` | steer, then queue as next turn on a lost race `ZM:2120-2185` | `steer: false` `adapter.rs:75-80` | med | Later: `turn/steer` with `expectedTurnId`; on error fall back to the queue Markhor already has |
| Plan mode | `collaborationMode: plan` needs `experimentalApi` | plan mode `A2:787-797` | n/a | refused `turn-policy.rs:6-13` | med | Turn on `experimentalApi` behind a version check; map `PlanMode::On` |
| Network in `workspaceWrite` | Commands have no network unless asked | same policy triple `A2:687-726` | full access everywhere `ZM:785-797` | `{type: workspaceWrite}` without `networkAccess` `turn-policy.rs:16-26` | med | Add `networkAccess` to the sandbox policy from a chat setting; surface network approvals clearly |
| Sandbox launch failure | Linux without bwrap / user namespaces, old Codex worktree mount bug (<=0.144) | none | sidesteps with full access `ZM:785-797` | none; every command just fails | med | Detect repeated sandbox-denied command errors and end with a typed hint; document bwrap for the VPS hub |

### Items, output, warm processes

| Case | What happens | T3 | Zeron | Markhor | Sev | Approach |
| --- | --- | --- | --- | --- | --- | --- |
| Parked stdout | Nobody reads a parked process; the pipe fills and the backlog joins the next turn | one long-lived reader per app-server `PR:406-466` | session loop keeps reading `ZM:1699` | `ParkedCodex` holds `lines` unread `codex-live.rs:27-36` | high | Give each parked process a drain task that keeps limits, drops item traffic, and hands the reader back on claim |
| Background commands | A dev server's `item/completed` arrives turns later | keeps settled turns, `hasPendingBackgroundWork` `A2:6570-6590` | `open_commands`, `thread/backgroundTerminals/list` `ZM:1776-1788`, `ZM:2355-2391` | late item shows as a new tool in the next run; reaper kills it after 30 min `srv/warm/warm-policy.rs:12` | med | Track open command ids per turn; drop late items for older turns; do not idle-reap while one runs |
| Binary updated while warm | Parked process runs the old CLI | n/a | replaces on path/mtime/size change `ZS:195-212`, `ZS:1157-1180` | fingerprint lacks it `srv/warm/warm-policy.rs:16` | med | Add canonical path + mtime of the binary to the fingerprint |
| Two agent messages in a row | Commentary and answer join with no space | coalesced per item | adds `\n\n` after each completed message `ZM:1815-1840` | deltas only `normalize.rs:69-78`, `normalize-items.rs:80-88` | med | Emit a paragraph break (or a new text block) when a new `agentMessage` item id starts |
| Plan updates | `update_plan` checklist | `turn/plan/updated`, `item/plan/delta` `A2:4299-4330`; tool on `A2:1333-1336` | plan events `ZM:1878-1882` | ignored `normalize.rs:119-123` | med | Map `turn/plan/updated` to a plan event (whole list each time) |
| MCP elicitation forms | Server asks the user a form | form parsing `provider/CodexMcpElicitation.ts:33-79` | forms asked, rest declined `ZM:2555-2572` | always declined `approval.rs:31-38` | med | Reuse the question card for simple forms; decline the rest |
| Slow MCP startup | Thread start waits on MCP servers | `mcp_optional_startup_grace_ms: 10000` `A2:1333-1336` | n/a | inside the 30 s handshake `adapter.rs:40` | med | Pass the grace in `config`; give `thread/start` its own longer limit |
| Always allow | `acceptForSession`, session scope for permissions | decision map + per-thread allowance `A2:565-606`, `A2:1878-1905`, `A2:5136-5145` | yes/no only | accept/decline, scope turn `approval.rs:51-73` | med | Add an "allow for this chat" decision mapped to `acceptForSession` / `scope: "session"` |
| Network approval text | Command approval for a host has no command | `approvalId ?? itemId`, `reason ?? command` `A2:5145-5153` | n/a | summary is the (empty) command `approval_summary.rs:9-35` | med | Show `networkApprovalContext` host/protocol when present |
| Probe time limit | ChatGPT model refresh is slow on a cold start | 20 s budget with per-call deadlines, cached catalog `CP:55-76` | 10 s, empty catalog is an error `ZM:272-360` | 5 s for spawn + init + all pages `app-server-probe.rs:20` | med | 15-20 s total; return the pages read so far on timeout |
