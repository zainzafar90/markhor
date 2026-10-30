# Warm agent sessions in T3 Code and Zeron

2026-10-25. Read-only study of `~/explore/t3code` @e9d6125 and `~/explore/comet` (Zeron) @4443e6b, paths relative
to each. `PSM` = `apps/server/src/orchestration-v2/ProviderSessionManager.ts`, `CA`/`CX` = its
`Adapters/{Claude,Codex}AdapterV2.ts`, `OC`/`PI` = `packages/provider-{opencode,pi}/src/server`; Zeron `S` =
`crates/engine/src/sessions.rs`, `H` = `crates/harness/src`.

## 1. T3 Code

**Lifecycle.** One live entry per provider session in a `Ref<Map>`; a repeat `open` reuses it and touches activity
(`PSM:2060-2078`). Every open, turn end and provider event re-arms an idle timer (`PSM:1160-1193`). When it fires,
the entry is released with reason `idle_timeout` (`PSM:1067-1138`). Default 30 min (`PSM:56`).

**Pin (`MAX_IDLE_PIN`, 4 h, `PSM:57`).** If the timer fires while the adapter reports background work
(`hasPendingBackgroundWork`), release is deferred and rechecked every idle window (`PSM:1084-1117`). The pin starts at
the first deferral; any provider event clears it (`PSM:1156-1159,1189`). Work silent for 4 h is released anyway with a
warning (`PSM:1119-1122`). Multi-thread sessions (Codex) also unload single idle threads after the same window
(`PSM:1505-1519`), which for Codex is `thread/unsubscribe` (`CX:6836-6842`). **Cap:** none; no count limit or LRU
in `PSM`, only a shutdown note "up to 15 sessions" (`PSM:2014`).

**Claude.** Uses the Agent SDK `query()` with an async-iterable prompt fed from a queue; the next turn is
`Queue.offer` of an `SDKUserMessage` (`CA:905-911,1018-1031`). Shape: `{type:"user", message:{role:"user",
content}, parent_tool_use_id:null, priority?, uuid?}` (`CA:1858-1885`); steers use `priority:"now"` (`CA:9954-9983`).
Fresh vs resumed process is `resume` vs `sessionId` (`CA:1358-1360`); `includePartialMessages: true` (`CA:1395`).
- Model/effort change: in place via `setModel` + `applyFlagSettings` (effort, fastMode, ultracode) (`CA:9254-9276`,
  `1248-1256`). Restart if thinking toggles or effort is cleared (`CA:1237-1246`).
- Permission/tools/MCP change: part of the policy key (`CA:2228-2254`); a new key closes and reopens the process with
  resume (`CA:9320-9329`). Plan mode is restored in place with `setPermissionMode` (`CA:9283-9299`).
- Refuses to replace a process still running background work (`CA:9303-9311`).
- Interrupt: `query.interrupt()` then `query.close()`, wait 10 s (`CA:9825-9832`). So Stop ends the warm process.
- MCP: sent once per process with `setMcpServers` over stdin, not argv (`CA:912-913,960-984`).

**Codex.** One `codex app-server` child per provider session, owned by the session scope (`CX:1539-1592`), shared by
its threads (`CX:238`). `thread/start` with cwd, model and `config` overrides (`CX:6617-6626`); `thread/resume` with
`excludeTurns:true`, unarchiving if needed (`CX:6648-6680`). Each turn is `turn/start` carrying model, effort,
approvalPolicy, sandboxPolicy, serviceTier, collaborationMode (`CX:800-814,6361`), so settings change per turn.
Mid-turn input is `turn/steer` (`CX:6817`). Stop is `turn/interrupt` per active turn; process stays (`CX:7104-7107`).
MCP: T3's server injected as `mcp_servers.t3-code` in thread config, per thread (`CX:1340-1370`).

**OpenCode 2.** One server process for all directories, shared across threads (`OC/v2/OpenCode2Server.ts:1`),
ref-counted by borrowers and closed 30 s after the last one leaves (`OC/OpenCodeServerOwner.ts:11,85-91,130-155`).
Sessions via `client.session.create` (`OC/v2/adapter.ts:3376-3381`); each turn may call `switchAgent` / `switchModel`
then `session.prompt` (`OC/v2/adapter.ts:3541-3565,3316-3325`). Stop is `session.interrupt` (`OC/v2/adapter.ts:
3702-3716`). MCP added per directory with `client.mcp.add`, removed on change and close (`OC/v2/adapter.ts:2988-3040`).

**pi.** One `pi --mode rpc` child per session (`PI/mcpInjection.ts:264-265`, `PI/adapter.ts:462-487`). Next turn is
`{type:"prompt", message, streamingBehavior:"steer"}` (`PI/adapter.ts:2497-2501`); resume is `switch_session`
(`PI/adapter.ts:2154-2157`); `set_model` / `set_thinking_level` live (`PI/adapter.ts:2266-2295`). Runtime mode is a
launch env var (`PI/mcpInjection.ts:296-300`). Stop is `abort`; compaction or restart stops terminate the process
(`PI/adapter.ts:2630-2655`). On a runtime-mode change the orchestrator restarts Claude and pi sessions; Codex and
OpenCode switch in session (`Orchestrator.ts:3814-3819`, `CA:356`, `CX:241`, `PI/adapter.ts:99`).

**Crash.** Event stream ending releases the entry as `runtime_error` (`PSM:1987-2007`); the next turn reopens with
resume. **Shutdown** releases all entries in parallel (`PSM:2015-2039`). **Restart:** no reattach; recovery marks
sessions `stopped`, runs `cancelled`, may queue a continuation run (`ProviderRuntimeRecoveryService.ts:580-630`).
**Orphans:** Claude runs in its own process group under a shell watchdog reading fd 3; when the server dies the pipe
hits EOF and the group gets TERM then KILL (`CA:316-349`). OpenCode servers go in a ledger (pid, pgid, start time,
command), reaped at boot after an identity check (`OC/OpenCodeServerLedger.ts:15-27,245-303`). Linux adds systemd
scopes (`apps/server/src/process/agentScope.ts:94-95`).

## 2. Zeron

**Lifecycle.** A completed turn on a steerable harness parks the run instead of ending it: child and steering
mailbox stay warm (`S:3768-3777,4771-4787`). The next message for that chat routes into the live run's mailbox
(`S:733-807`). Idle reaper: 30 min, 5 min for voice orchestrator chats, `ZERON_SESSION_IDLE_MS` override
(`S:3778-3788`). It cancels the run's interrupt token and ends `Idle` (`S:3931-3980`).

**Pin equivalent.** Reap is deferred a full window while `turn.background_live()` (`S:3953-3965`); a live subagent
stretches the window to 8x idle (4 h) from its last activity (`S:3789-3795,3937-3941`). A pending CLI update retires
a parked child at once (`S:3910-3929`). **Cap:** none found in `S`. **Routing:** `same_runtime` = send as is,
`reconfigures_in_place` = send with `SteerMessage.config`, else replace (`S:102-120`, `H/lib.rs:206-225`). A credential
or binary change forces replace (`S:767-778`). Replacing kills background work, so in-place wins (`H/lib.rs:206-212`).

**Claude.** `claude --print --input-format stream-json --output-format stream-json --verbose
--include-partial-messages --replay-user-messages --thinking-display summarized --permission-prompt-tool stdio`, plus
`--model`, `--effort`, `--permission-mode`, `--settings` (`H/claude/mod.rs:273-332`), `--resume=<id>` (`:343-345`).
Opens with an `initialize` control request, `perTaskStopAffordance:true` (`H/claude/wire.rs:562-573`). Next turn is
a stdin line `{type:"user", uuid, priority:"now"|"next", message:{role:"user", content}, parent_tool_use_id:null}`
(`H/claude/wire.rs:486-500`).
- Model/effort/fast/thinking/ultracode: in place, `set_model` then `apply_flag_settings` control requests written
  before the prompt (`H/claude/mod.rs:654-659,1419-1438`, `wire.rs:577-594`).
- cwd or `auto_approve` change: new process (`H/claude/mod.rs:657-659`). No `set_permission_mode` use.
- Stop turn: `{subtype:"interrupt", cancel_queued:true}`, process stays (`H/claude/mod.rs:1461-1476`, `wire.rs:
  597-605`). Teardown: plain `interrupt`, then SIGTERM, then SIGKILL after grace (`H/claude/mod.rs:1508-1530`).
- MCP: `--mcp-config` at spawn, merged with user servers, once per process (`H/claude/mod.rs:359-365`).

**Codex.** `codex app-server` (`H/codex/mod.rs:836`). `thread/resume` (unarchive on demand) else `thread/start`
(`H/codex/mod.rs:1024-1043,1480-1512`). Next turn `turn/start`; mid-turn `turn/steer`, falling back to a queued
`turn/start` (`:1240,2120-2160`). Model/effort/tier change in place via the next `turn/start`; cwd or approval change
replaces (`:637-655`). Stop is `turn/interrupt`, app-server stays (`:632-636,2238`). MCP: dotted
`mcp_servers.<name>.*` overrides in `thread/start` config (`:1311-1320`).

**OpenCode.** `opencode serve --port --hostname 127.0.0.1`, one server per run, MCP via `OPENCODE_CONFIG_CONTENT` at
spawn (`H/opencode/mod.rs:615-629,862-883`). Turn is `POST /api/session/{id}/prompt` (2.x) or `prompt_async` (1.x);
model set on the session; stop is `/interrupt` (`:22-34`). Model/effort in place (`:543-549`).

**pi.** `pi --mode rpc --no-themes` (`H/pi/mod.rs:158`); turn `{type:"prompt", message, images,
streamingBehavior:"steer"|"followUp"}` (`:570`); `set_model` / `set_thinking_level` live (`:300-306,649,687`); MCP as
`--extension` (`H/pi/mcp.rs:11`). Stop is `clear_queue` + `abort`, then teardown, since pi does not stop in place
(`H/pi/mod.rs:852-866`, `H/lib.rs:199-205`).

**Crash.** Child death while parked ends the run clean `Idle`; mid-turn it is `Done{Errored}` (`S:3984-4010`). Next
message spawns fresh with resume. **Engine death:** Claude exits on stdin EOF (`H/claude/mod.rs:993-995`); each
child has its own process group and `kill_on_drop` (`H/process/owned.rs:13-18`, `H/claude/mod.rs:372`). No pid file
found. **Boot:** journals not ending in `Done` are stamped aborted and auto-resumed, max 3 in a row, under 12 h old
(`crates/engine/src/run_journal.rs:1-10`, `S:1495-1518`).

## 3. Takeaways for Markhor

- Park after a clean turn end, keyed by chat; reap after 30 min idle. Both apps agree (`PSM:56`, `S:3785`).
- Defer reaping while the agent reports background work, but cap it (4 h) and reset on activity (`PSM:1084-1122`).
- Decide each send: same / reconfigure in place / replace. Replace only on cwd, permission mode, MCP config,
  credential or binary change; model and effort go in place (`H/claude/mod.rs:651-659`, `CA:9254-9276`).
- Never replace a process that runs background work; refuse or wait (`CA:9303-9311`, `H/lib.rs:206-212`).
- Stop in place where the wire allows (Claude `interrupt` + `cancel_queued`, Codex `turn/interrupt`); TERM then KILL
  the process group only on teardown or timeout (`H/claude/mod.rs:1508-1530`).
- One process group per agent, killed when the server dies: stdin EOF plus T3's fd-3 watchdog (`CA:316-349`).
- On restart don't reattach: mark runs interrupted, resume by native session id, few auto-resumes (`S:1495-1518`).
- Neither app caps warm count. A small LRU cap (own suggestion, untested) would bound memory.
