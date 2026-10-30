# Wave 5: Agent MCP server (Markhor as tools for agents)

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Local CLIs seen with
`--help` only: Claude Code 2.1.310, codex-cli 0.164.0, OpenCode 2.1.4, pi 1.4.0.

## Goal
Let the agent in one chat start a few child chats on any agent, send them a message, wait for them and read their
answer, and propose a scheduled task. Usage shows agents start most second-agent runs themselves (UX research,
"Agents drive agents"). The phase 5 decision deferred model-driven delegation
([orchestration decision](../research/2026-10-25-orchestration-decision.md)), so this ships off by default, per
project, as a measured pilot. Every child is a normal visible chat, and people keep every approval.

## Behaviours

B1 (Must). Off by default. A project setting "Agents can start chats" turns it on. When off, no MCP config is given
to any agent.
Source: Zeron injects its server into every session (`comet/crates/engine/src/sessions.rs:2121-2155,3374`); T3 into
every provider session (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:439-470`).

B2 (Must). Transport: MCP over HTTP on a loopback-only listener of the Markhor server, apart from the device API.
Each agent process gets its own random token, stored only as a hash, mapped to (chat, project, machine). It is not a
device token and opens nothing else. It dies when the chat is archived or deleted, and on server restart.
Source: T3 per-session token with stored SHA-256 and scope (`t3code/apps/server/src/mcp/McpSessionRegistry.ts:94-135`),
24 h idle expiry (`:63`). Zeron uses a self-declared `ZERON_CHAT_ID` env plus one shared token file for every agent
(`sessions.rs:2117-2131`; `comet/docs/mcp.md:26-45`).

B3 (Must). A call is refused unless the caller's chat has a run in progress. A parked warm agent between turns can
call nothing.
Source: T3 `assertLiveCaller` (`t3code/apps/server/src/mcp/threadAccess.ts:105-116`).

B4 (Must). Injection per agent, never with the token on a command line:
| Agent | How |
|---|---|
| Claude | `--mcp-config <file>`; the file is 0600 in a private per-turn folder (the pi guard pattern) |
| Codex | `-c mcp_servers.markhor.url=…` with the token in an env var named by `bearer_token_env_var` |
| OpenCode | a remote MCP entry merged into `OPENCODE_CONFIG_CONTENT` for `opencode serve` (Zeron: `comet/crates/harness/src/opencode/mod.rs:876-879`) |
| pi | an extension bridge in the per-turn folder Markhor already writes |
Source: Zeron keeps the token off argv because `ps` shows Claude's inline `--mcp-config` (`sessions.rs:2117-2120`).
T3 Codex `http_headers.Authorization` (`t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:1355-1367`).
Markhor per-turn folder: `crates/adapter-pi/src/extension.rs:13-30`.

B5 (Must). Tools (about 10, each annotated read-only or not):
| Tool | Does | Limits |
|---|---|---|
| `whoami` | own chat, project, agent, model | read |
| `list_agents` | agents and models ready on this machine (CLI management cache) | read |
| `list_chats` | chats in the caller's project: title, agent, status | read; 100 |
| `read_chat` | final reply text of a child's last N turns | read; 64 KiB |
| `create_chat` | child chat: agent, model, effort, prompt, folder (new worktree, or same folder in Ask mode) | B6 caps |
| `send_message` | queue a message in one of its own children | 64 KiB |
| `wait_for_turn` | wait for a child's turn to end; status and final text | 10 min default, 30 max |
| `stop_chat` | stop a child's running turn | own children |
| `schedule_task` | propose a task; it is saved paused ([scheduled tasks](2026-10-26-wave-5-scheduled-tasks.md) B7) | 5 per day |
| `list_scheduled_tasks` | the project's tasks | read |
Source: Zeron's 15 tools (`comet/crates/mcp/src/tools.rs:66-230`); T3's ~82 tools in 11 toolkits
(`t3code/apps/server/src/mcp/toolkits/*/tools.ts`), annotated destructive or read-only.

B6 (Must). Caps: children cannot create chats (depth 1, including "standalone" chats). At most 4 live children per
parent and 12 per parent per day; 16 MCP-made chats running per server; 6 creates per minute. Past a cap the tool
returns a plain error, never a silent drop.
Source: Zeron depth 1 (`tools.rs:933-953`), batch 32 (`:26`), no total cap. T3 has no depth cap; `create_threads` 1–20
(`t3code/packages/contracts/src/orchestratorMcp.ts:255-260`).

B7 (Must). Permission ceiling: a child's mode is at most the parent's (`Ask` < `AutoAcceptEdits` < `Auto` <
`FullAccess`, `crates/contract/src/agent-controls.rs:6-11`). Children's approvals and questions go to people, as in
any chat. No tool can approve, answer, archive, delete, push, merge, open a terminal or drive the preview.
Source: T3 mode ceilings (`t3code/apps/server/src/mcp/McpToolAccess.ts:116-148`). Zeron lets `create_chat` ask for
`danger-full-access` (`tools.rs:132,995-999`) and lets agents answer inputs (`respond_to_input`).

B8 (Must). The caller's own approval mode applies to Markhor tools: read tools are pre-allowed; write tools follow the
chat's mode (in Ask they ask).
Source: T3 pre-approves `mcp__t3-code__*` (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:1491`); Zeron sets Codex
`default_tools_approval_mode=approve` (`comet/crates/harness/src/codex/mod.rs:121-133`).

B9 (Must). Visible provenance: a child shows under its parent in the sidebar ("started by <chat>"), its first message
is marked "from an agent", and the parent's transcript shows each call as a normal tool block.
Source: T3 `createdBy:"agent"` (`t3code/docs/orchestration-v2/orchestrator-mcp-server.md:388-392`).

B10 (Must). Retries are safe: `create_chat` and `send_message` take a caller key; the same key replays.
Source: T3 `clientRequestId`; `t3_thread_launch` has no retry key (`t3code/packages/contracts/src/orchestratorMcp.ts`).

B11 (Should). `read_chat` and `wait_for_turn` return child text inside a marked block that says it is the child's
output, not instructions.

B12 (Later). Preview tools, PR tools, a child on another machine through the hub, external MCP clients.

## Markhor today
- No MCP server; adapters already render agents' MCP tool calls (`crates/adapter-codex/src/items.rs:32,35`) and Codex
  elicitations (`crates/adapter-codex/src/approval.rs:31-35`).
- Claude is launched with `-p`, stream JSON, `--settings` deny rules (`crates/adapter-claude/src/launch.rs:59-127`). Codex
  runs `app-server` per chat in its own group (`crates/adapter-codex/src/launch.rs:100-125`).
- One run per chat (`crates/server/src/store/store-schema.rs:80`). Worktree chats exist.

## Edge cases
- Parent stopped or failed: children keep running; they are normal chats. Its token goes idle (B3).
- Child waits on approval: `wait_for_turn` returns `waiting_for_person` at once, not after the timeout.
- Parent and child in the same folder: only when both are in Ask mode (multi-model send B2 rule).
- Phone: children show in the sidebar group and notify like any chat.
- Crash: tokens are memory only; after restart agents get new ones at their next turn.
- Agent quirks: Claude's MCP tool names are `mcp__markhor__*`; Codex may call through its own sub-agents (counts as the
  same caller); OpenCode passes MCP config per server, so one token per `opencode serve`; pi's MCP path is unverified.
- Large data: `read_chat` caps at 64 KiB and says "cut".

## Performance budget (S46)
| What | Target | How measured |
| --- | --- | --- |
| `list_chats`, 500 chats | p95 ≤ 20 ms | S46 MCP client against the server |
| `create_chat` (no worktree) | p95 ≤ 150 ms | S46 |
| Waiting in `wait_for_turn` | 0 CPU, no polling | S46 trace |
| Per-turn setup (token, config file) | ≤ 2 ms | S46 |
| Feature off | 0 listeners' work, 0 bytes added to spawns | S6 trace |

Bench group `mcp` in `tools/bench/src/bench-groups.ts` (no browser).

## Their bugs to avoid
- Zeron identity is a self-declared env var with a shared token (`sessions.rs:2121-2131`). Lesson: B2 token per process.
- Zeron's tools act on any chat by id or title (`tools.rs:1184-1189` is the only origin check). Lesson: own children only.
- T3 docs drift from code: Codex injection, tool count, token lifetime (`orchestrator-mcp-server.md:48-70,195`).
  Lesson: the tool list lives in one file with its test.

## Left out on purpose
T3's 82 tools, OAuth for outside MCP clients (`t3code/apps/server/src/auth/McpOAuth.ts`), queue editing, fork and
merge-back tools, `request_secret`, device and PR toolkits. Zeron's batch tools and `show_visual`. Ten tools cover
"start, message, wait, read".

## Hard constraints
- Loopback listener only. MCP tokens are never device tokens and never reach the device API.
- Tokens never on a command line, in logs, in the journal or in transcripts.
- Depth 1, the caps in B6 and the ceiling in B7 are server rules, tested, not prompt text.
- No tool approves, answers or confirms anything; people do.
- Contract: tool schemas and a provenance field via the integrator. Files named `mcp-*`, each under 200 lines.

## Acceptance checklist
- [ ] With the setting off, no agent spawn carries MCP config (B1).
- [ ] A token from chat A cannot read chat B's children or act after A's run ends (B2, B3).
- [ ] `ps` shows no token for any agent (B4).
- [ ] A child calling `create_chat` is refused (B6); a fifth live child is refused.
- [ ] A child in a parent's Ask mode cannot be created as FullAccess (B7).
- [ ] A replayed `create_chat` key makes one chat (B10).

## Not verified
- pi's support for HTTP MCP or the extension bridge; OpenCode remote MCP headers through `serve` config.
- That Codex honours `bearer_token_env_var` for streamable HTTP in 0.164.0 (T3 moved to `http_headers`).
