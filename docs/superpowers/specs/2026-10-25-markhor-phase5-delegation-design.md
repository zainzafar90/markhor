# Markhor phase 5: sub-agents and delegation

Status: **draft for Zain's approval** (2026-10-25). Builds on the phase 1–4 contracts and the decision in
`docs/research/2026-10-25-orchestration-decision.md`. Sourced research: `docs/research/2026-10-25-orchestration-notes.md`.

## Why

Zain wants to ask any agent to bring in another ("Claude, get Codex to implement this", and the reverse), with T3
Code's good ideas but not its cost blowups or bugs, built to Markhor's own practices, and proven by measurement before
anything becomes a default.

## Goals, in build order

1. **See and control each agent's own sub-agents** (needed regardless; also a precondition for any measurement).
2. **Fix usage accounting** so cost is comparable across agents.
3. **Delegation pilot:** any agent can start, message and cancel another agent as a normal Markhor chat, approval-gated,
   off by default. The "Hand off" button in the UI uses the same machinery.
4. **Benchmark harness** that can prove or kill delegation and handoff by the promotion rule. Running it costs quota
   and waits for Zain's go.

## Non-goals

Swarms and agent teams; best-of-n; automatic fix loops; switching provider inside a chat; a status-polling tool;
steering agents away from their own sub-agents.

## Anti-goals (each is a known T3 or ecosystem failure)

- A tool call that blocks while a child works (T3 #11168).
- Idempotency that depends on in-memory state (T3 #16184).
- A child run whose result is silently dropped (T3 #21772, #24327).
- Instructions injected into system prompts, or tool lists that change mid-session (cache breaks; T3 #23525 ran 3.5x).
- Kill-and-resume instead of interrupt (T3 #10955).
- Concurrent `git worktree add` on one repo (T3 #15541).

## 1. Native sub-agents: visible and switchable

- Per chat setting `subagents: off | on`, default **on** for Claude and OpenCode (as today), **off** for Codex until
  measured (it is on by default in Codex 0.164 and Markhor neither shows nor limits it today).
- **Off is enforced:** Codex via config at thread start (`agents.enabled=false` or the per-version equivalent; verify),
  Claude via a deny rule for its `Agent` tool, OpenCode via its `subagent` permission. Caps are shown only where the
  agent enforces them.
- **Visible:** children's activity is a collapsible group in the transcript (Claude `parent_tool_use_id` and `task_*`
  events; Codex `collabAgentToolCall` and child threads; OpenCode `parentID` sessions), with their usage.
- **Honest usage:** where an agent doesn't report children's usage, the total says "unknown", never a smaller number.

## 2. Usage accounting

`Usage` gains explicit fields: uncached input, cache read, cache write (5-minute and 1-hour separately where the agent
reports them), output. Each adapter maps its native numbers exactly (today Codex counts cache reads inside input and
Claude doesn't). A dated price table turns usage into cost. Golden fixtures per adapter.

## 3. Delegation pilot

**Tools** (one Markhor MCP server, the same three tools for every agent, frozen descriptions ≤ 600 characters total,
enforced by a size test):
- `start_agent { name, agent, task, workspace = worktree | same_folder, model? }` → returns at once:
  "awaiting approval; its report will arrive as a message here". `name` is the idempotency key, the child chat's title
  and its handle. `same_folder` is forced read-only.
- `message_agent { name, text }` and `cancel_agent { name }`.

**Server:**
- `POST /mcp` on the existing server, loopback only, hand-written JSON-RPC, `tools/list` a constant byte string, no
  `instructions` in `initialize`.
- Per-run tokens: 32 random bytes, only the hash kept, passed by environment variable, valid only while that chat's run
  is active; an MCP token can never call `/v1`.
- Durable `delegations` table: unique (parent chat, name) plus an input hash; ids for the child chat and its first
  command minted at insert, so every retry converges.
- Every start is an approval card (auto-allow is a per-chat setting, never inherited); decisions outlive the turn.
- The child is a normal chat (sidebar, own worktree by default, steerable). It gets one first message: a one-line
  header, the task and the project's reference lines. Never the parent's transcript; never a system prompt.
- Results: every terminal run of the child records a report (4 KiB cap plus a link), deduplicated by run id, written in
  the same transaction as the run's end. The parent is woken by **one** queued message per batch (2 s debounce,
  12 KiB cap, exactly once); never by interrupting a running turn.
- Caps: depth 1 (configurable to 2), 3 active children per parent, 20 per tree, 6 delegated runs per server.
- Permission ceiling: a child is never broader than its parent; agents can never decide approvals.
- Cache: the tool set is fixed from a chat's first turn; turning delegation off later keeps the tools and the server
  answers "off here"; turning it on mid-chat warns of one uncached re-read; children inherit the agent's own sub-agent
  cache TTL; interrupt natively and keep the process.
- Worktrees: `git worktree add` serialised per repo; a timeout is "unknown", then inspect and adopt or remove.
- OpenCode: a chat with delegation on gets its own `opencode serve` with the MCP config in its environment (no stable
  runtime MCP add in v2.0.32).

**Package:** `crates/orchestration` (`markhor-orchestration`), pure functions with no I/O: delegation state and its single
`transition` function, call parsing, caps, ceiling, replay, wake planning, result capping, brief text, the frozen tool
list and JSON-RPC encode/decode. Dependency direction: contract ← orchestration ← server. Package rules on top of
ENGINEERING.md: no `String` errors (rejection, infrastructure and bug are separate enum variants); functions ≤ 60
lines and nesting ≤ 3; one owner function per state machine with a transition test; a crash/restart test for every
delivery path before merge.

## 4. Benchmark harness

`tools/agent-bench`, driving Markhor's API: 30+ tasks with held-out tests (SWE-rebench after model cut-offs,
Multi-SWE-bench TS/Rust/Go, and private re-broken fixes from Zain's repos, including multi-part parallel tasks);
arms: single agent, native sub-agents, delegation, handoff, fresh cross-model review. Paired log-ratios, task-clustered
bootstrap, promotion rule from the decision doc. Resumable and idempotent. **Estimated API-equivalent cost: pilot (10
tasks) ≈ $110, full (30 × 2) ≈ $650–700**; on subscriptions it is quota, spread over about two weeks. Nothing runs
without Zain's go.

## Contract additions

Events `delegation.requested`, `delegation.state_changed`; `conversation.created` gains `parent`; block kind
`delegation`; chat settings `subagents`, `delegation`, `delegation_auto_allow`; receipt `origin: user | markhor`;
`ConversationSummary.parent_conversation_id`; `TurnRequest.markhor_mcp`; explicit `Usage` fields; routes
`POST /v1/delegations/{id}/decide`, `/cancel`, `GET /v1/conversations/{id}/delegations`, chat settings, `POST /mcp`.
Golden fixtures, Rust and TS readers, `markhor rebuild` parity.

## Done means

- Rust and web checks pass; all bench gates pass; every new file ≤ 200 lines.
- Crash tests: abort after each start step → exactly one child chat, worktree and brief; restart with an unsent report
  → woken exactly once; duplicate and concurrent calls → one delegation.
- Golden tests: `tools/list` bytes; identical agent arguments on turn 1 and turn N.
- Live check with real agents in all six directions (Claude ↔ Codex ↔ OpenCode), approval-gated, on the VPS and Mac.

## Calls made for Zain to check

- Codex's own sub-agents default to off in Markhor until measured.
- Delegation is off by default and every start needs an approval click unless auto-allow is on for that chat.
- Three tools only; no status polling.
- The benchmark is built but not run without your go.
