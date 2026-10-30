# Wave 6: ACP agents

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Local binaries were
read with `strings` only; nothing was run.

## Goal
Run any agent that speaks the Agent Client Protocol (ACP, JSON-RPC over stdio) as a Markhor chat, through one generic
adapter: Gemini CLI, Hermes, Grok, Devin, Cursor and others. Same chat, queue, approvals, recovery and usage rules as
the four native adapters. Claude, Codex, OpenCode and pi keep their native adapters.

Depends on: wave 5 [CLI management](2026-10-26-wave-5-cli-management.md) for the agent status card pattern (ACP
agents get a card, but Markhor never installs them).

## Behaviours

B1 (Must). One adapter crate speaks ACP for every ACP agent. An ACP agent is configured on the server: id
(`hermes`), label, binary path, fixed argument list, and an allowlist of extra environment variables. No shell, no
download. The config is one validated file in the data dir, managed by `markhor acp add|list|remove`, like peers.
Source: Zeron has one `AcpAgentSpec` per agent compiled in (`comet/crates/harness/src/acp/mod.rs:87-180`). T3 has one
generic `acpRegistry` driver with `source = registry | local` and a `commandPath` (`t3code/packages/provider-acp-registry/src/settings.ts:1-70`).
Markhor peers CLI (`crates/server/src/peer/peer-cli.rs:9-17`).

B2 (Must). `initialize` sends protocol version 1 and client info `markhor`, and declines the client file system and
terminal: the agent reads and runs in the chat's folder itself, as the native agents do. A request for `fs/*` or
`terminal/*` gets "method not found".
Source: Zeron declines both (`acp/mod.rs:2575-2602`). T3 offers them per agent flavor (`t3code/packages/provider-acp/src/server/AcpSessionRuntime.ts:1769-1781`;
`adapter.ts:1980-1988`).

B3 (Must). A chat's first turn calls `session/new` with the chat's folder. Later turns resume with `session/load`
when the agent advertises `loadSession`, else `session/resume`, else a fresh session with a seam row "This agent
can't resume; the earlier conversation was not carried". History replayed during a load is not shown twice.
Source: Zeron falls back to fresh only on "session not found"-type errors and drops replay (`acp/mod.rs:3404-3507`).
T3 errors with no fallback (`AcpSessionRuntime.ts:2155-2205`).

B4 (Must). Updates map to Markhor blocks:
| ACP update | Markhor |
|---|---|
| `agent_message_chunk` | reply text delta |
| `agent_thought_chunk` | thinking delta |
| `tool_call`, `tool_call_update` | tool block; output kept with today's preview caps and blobs |
| `plan` | to-do list (wave 2 todo panel) |
| `available_commands_update` | agent commands for `/` (`crates/contract/src/agent-commands.rs`) |
| `usage_update` | context meter |
| other | ignored, counted in the adapter's notes |
Source: Zeron `map_update` (`comet/crates/harness/src/acp/normalize.rs:348-445`); T3 `runtimeModel.ts:1325-1560`.

B5 (Must). `session/request_permission` becomes a Markhor approval card answerable from any device. The card lists
the agent's options by kind (allow once, always allow, reject). The chat's permission mode may auto-answer only with
an option whose kind is an allow kind; if none exists, it asks. A request for another session id is refused.
Source: Zeron auto-accepts and falls back to the first option when no allow option exists
(`normalize.rs:490-501`, `acp/mod.rs:3130-3157`). T3 decides by policy (`t3code/packages/provider-acp/src/server/clientPolicy.ts:192-236`).

B6 (Must). Stop calls `session/cancel`. The turn ends with the `stopReason` the agent returns (`end_turn` →
done, `cancelled` → stopped, `refusal`/`max_tokens` → failed with the reason). If the process dies mid-turn, the
outcome is unknown, never done.
Source: Zeron maps stopReason to the turn result (`acp/mod.rs:17-18`), after "adapter-mediated ACP kept
manufacturing done-status bugs" with Claude and Codex (`acp/mod.rs:8-11`).

B7 (Must). Sign-in: when the agent returns auth required, the chat says "Sign in to <agent>" and lists the agent's
auth methods. A method of type `terminal` opens a wave 5 terminal tab with that command. Markhor never calls
`authenticate` with a method that opens a browser nobody is watching, and never handles a token.
Source: Zeron runs only the agent's own default method (`acp/mod.rs:3517-3573`). T3 runs terminal methods in a PTY in
settings (`t3code/packages/provider-acp-registry/src/server/auth.ts:18,43`).

B8 (Must). Capabilities come from `initialize`: interrupt (always), steer (off), model in place (only with
`session/set_model`), fork (only with `session/fork`). Models come from the agent's session reply, or a single
"Default" entry. Rewind is "chat only, fresh session" unless fork is advertised.
Source: Markhor `Capabilities` (`crates/contract/src/adapter.rs:21-28`). T3 rejects a model change the session can't make
(`t3code/packages/provider-core/src/server/selectionTransition.ts:19-31`).

B9 (Should). A turn with no update for 10 minutes shows "No activity from <agent> for 10 min · Stop" and stays
running. Markhor does not kill it.
Source: Zeron's Grok stall detector, because Grok's `session/prompt` can hang (`acp/mod.rs:143-148,228-292`).

B10 (Should). First presets, each only a suggested command the user confirms: Hermes `hermes acp` and Grok
`grok --no-auto-update agent --no-leader stdio` (from Zeron's specs), Devin `devin acp`, and Gemini CLI (flag to confirm). OpenCode also has an ACP
server (binary string "Start an Agent Client Protocol server" in 2.1.4) but keeps its native adapter.

B11 (Later). The public ACP registry, an add-agent UI, `session/list` import, MCP over ACP, client terminals.

## Markhor today
- The agent list is a closed enum and a database CHECK (`crates/contract/src/harness.rs:3-11`;
  `crates/server/src/store/store-schema.rs:43`). pi was added by patching the CHECK in v10
  (`crates/server/src/store/store-schema-harness.rs:5-17`). ACP needs an open set: an `acp` agent plus an id.
- Adapters are chosen at serve time with `--harness` (`crates/server/src/serve-cli.rs:46-75`,
  `crates/server/src/adapter-select.rs:15-36`). The fake adapter tests every rule without a live agent.
- On this Mac: `hermes` (a Python install with an `acp_adapter` folder) and `cursor-agent` 2025.09.12 are on PATH; no
  ACP strings were found in `cursor-agent`. Gemini CLI, Grok and Devin are not installed.

## Edge cases
- Crash and boot recovery: ACP has no common "read history" call, so a turn cut by a Markhor crash settles as unknown
  with "Send again" (today's dispatch-unknown path), unless `session/load` replays a finished reply.
- Phone and two devices: nothing new; approvals and stop already work from any device.
- VPS vs Mac: an ACP agent is configured per machine; the picker shows only that machine's agents.
- Large output: tool output follows Markhor's preview caps (Zeron caps diffs and outputs at 16 KB and 64 KB,
  `normalize.rs:348-445`).
- Agent quirks: Antigravity deadlocks on cancel after a tool (`acp/mod.rs:1127-1130`); Grok sends its own turn-end
  extension (`acp/mod.rs:228-292`); Devin's model ids differ from what the session selects
  (`comet/crates/harness/src/acp/devin_models.rs:5-11`). These are per-agent notes in the preset, not code paths, until
  one is enabled.

## Performance budget (S53)
| What | Target | How measured |
| --- | --- | --- |
| Turn start to first delta, fake ACP agent vs fake adapter | +≤ 30 ms | S53, a scripted ACP stub |
| Per update mapping | p95 ≤ 50 µs | S53, 10,000 chunks |
| Markhor memory per live ACP chat (excluding the agent) | ≤ 2 MiB | S53 RSS delta |
| Idle | 0 when no ACP agent is configured | S6 unchanged |

## Their bugs to avoid
- Zeron's permission fallback to the first option can approve a reject option (`normalize.rs:498`). Lesson: B5.
- T3 downloads registry binaries where the sha256 is optional (`t3code/packages/provider-acp-registry/src/server/AcpRegistrySupport.ts:131,1483-1490`).
  Lesson: no downloads.
- T3's load has no fresh-session fallback (`AcpSessionRuntime.ts:2155-2205`). Lesson: B3's seam.

## Left out on purpose
T3's 8,459-line ACP adapter and registry stack, per-agent subagent tailing (Zeron reads Grok's session files,
`comet/crates/harness/src/acp/subagent.rs:1-17`), elicitation forms, steering extensions, and using ACP for the four
native agents.

## Hard constraints
- Fixed argv, no shell; config validated at load and failing fast (ENGINEERING.md). Never auto-pick a non-allow option.
- Widening the agent enum and CHECK, and the ACP config, are contract and schema changes for the integrator.
- Adapter files named `acp-*`, under 200 lines; tests use a scripted ACP stub, never a live agent.

## Acceptance checklist
- [ ] A scripted ACP stub runs a full turn: text, thinking, a tool, a plan, done (B4, B6).
- [ ] Permission requests become cards; a request with only reject options never auto-answers (B5).
- [ ] Resume uses load or resume; an agent with neither gets the fresh-session seam (B3).
- [ ] Stop sends `session/cancel`; a killed agent ends unknown (B6).
- [ ] `fs/*` and `terminal/*` requests are refused (B2). S53 passes.

## Not verified
- Gemini CLI's ACP flag and protocol version; whether Hermes and Cursor builds on this Mac speak ACP v1. No live run.
- How each preset agent reports usage and models.
