# Orchestration research notes (raw, for synthesis)

## Claude Code 2.1.310
- Agent/Task tool; fresh child (own system prompt, delegation prompt, CLAUDE.md, git status; no parent history) or fork (inherits system prompt, tools, model, history; default since 2.1.302). Only final report returns.
- Limits: 20 concurrent, depth 3, no session total cap. Background by default from main convo. Agent teams experimental, interactive only (not -p). isolation: worktree branches from default branch.
- Caching: fresh child = new prefix, no parent cache read; fork reads parent cache. Child TTL 5 min default (main 1 h only on subscription). agent teams ~7x tokens (docs).
- Blowups: #94013 (3 agents 1.7M), #66023 (46 Opus agents ~3M), #99360 (16 children 19.65M cache writes vs 0.22M main), #103309 (5-min TTL expiry while waiting on Bash; 54% weekly limit <24h).
- Control: stream-json `parent_tool_use_id`, task_started/progress/updated/notification, background_tasks_changed; SDK stopTask, maxBudgetUsd; no steer API; model decides spawning (can deny Agent). Hooks SubagentStart/Stop.
- Issues: runaway #68110 #68619 #85422; child usage under-reported ~30x output #100154 #100830 #97763; -p exits while children run #85066 #94392; children killed 600s after idle #98170; permissions not signalled #99887; bypass not inherited #83421.
- Markhor today drops frames with parent_tool_use_id (adapter-claude normalize.rs:96,126).

## Others + evidence
- Conductor: per-task workspace/branch/worktree; no orchestrator; coordination by convention. Claude Squad: tmux + worktree per agent, no coordination; lost prompt before CLI ready #266. Crystal dead → Nimbalyst. Vibe Kanban sunset (company shut Apr 2026), worktree cleanup #765, ghost runs #1571. ruflo/claude-flow: claims not backed (#1058, #4115). Amp: task subagents fresh context + summary back; Oracle read-only stronger model on request; handoff fresh thread; @T- thread mentions. Cursor cloud agents: VM per agent, branch.
- Anthropic research: multi-agent +90.2% on research eval; tokens explain 80% variance; agents ~4x, multi-agent ~15x chat tokens; coding poor fit.
- Claude agent teams ~7x tokens.
- Codex docs: subagents consume more tokens; parallel writes collide.
- Cognition 2025: don't build multi-agents. Cognition 2026: clean-context diff-only reviewer catches ~2 bugs/PR, 58% severe; smart friend escalation; manager+children live; parallel writer swarms didn't catch on.
- Google Kim et al 2025: multi-agent −39–70% on sequential tasks; centralized +80.9% on parallelizable; independent agents amplify errors 17.2x vs centralized 4.4x.
- MAST: failure rates high.
- Best-of-n + test filter + selector: SWE-bench Verified Opus 4 72.5→79.4, Sonnet 4 72.7→80.2 (~+7 pts) at ~n× cost.
- Caching: Anthropic writes 1.25x (5m) / 2x (1h), reads 0.1x (0.05x Opus/Sonnet 5.5), TTL refresh on hit, tools→system→messages; tool changes invalidate all. Claude Code: model/effort/MCP/compaction break cache; subagents don't read parent cache, forks do; each directory own cache (worktrees miss each other's cache!); child TTL 5m. OpenAI GPT-5.6+: reads 0.1x, writes 1.25x (30m)/2.5x (12h); breaks on tools/model/effort/format/compaction rewrite.
- Win big: (1) parallel worktree sessions on independent tasks (speed), (2) read-only summary subagent on cheaper model, (3) fresh-context diff-only reviewer, (4) best-of-n + tests + selector (+7 pts), (5) oracle escalation on request, (6) forks reusing parent prefix + stable layout.
- Lose: parallel writers same files/dependent tasks (−39–70%), negotiating swarms, mid-session model/effort/tool switches, agent teams routine (7x), assuming caches cross worktrees.
- Risk: claude -p / Agent SDK on subscription draws separate monthly credit since 2026-06-15.

## T3 Code (main 8176b58)
- App-owned MCP server at 127.0.0.1/mcp, key t3-code, injected per provider with scoped expiring token. Main tool delegate_task(task, target{provider,model}, role, mode async|wait, isolation shared|worktree, clientRequestId). 17 tools ~14.7k chars descriptions (delegate_task 3.3k).
- Child gets task prompt + role only; parent history NOT copied. worktree from parent's local commit.
- Results: wait / task_status / end turn; async completions merged into one wake "cohort"; inline up to 16 KB then task_status; replay from event store (survives restarts).
- Lazy forks: native provider fork when same provider, else portable context. Merge-back lossy (240 chars per item). Provider switch lossy (16k token budget).
- Permissions: children same or narrower; agents answer questions but cannot approve.
- COST: #23525 forcing delegate_task over native subagents: 19→56 subagents, 123M→432M tokens (3.5x), 13%→37% weekly, 1h13→2h48. #22749 1h vs 5m TTL for children: maintainer fleet data 353 sessions 25.3B cache reads → forcing 5m costs ~9.5% MORE; fix = follow subagentPromptCacheTtl. #10955 Stop = kill + --resume rewrites 75k cached tokens. #23086 cold 554k resume all writes.
- Bugs: #11168 wait dies at 5-min HTTP timeout → double dispatch; #23175 parallel delegate serialised; #21772/#24327 results lost; #16184 duplicates after restart; #15429 no subagent usage.
- Storage: #21154 1.2–1.8 GB/day, 17 GiB DB, streaming chunks as permanent events; #19105/#24003 one commit per event 100–155x writes; #17845 soft delete keeps rows; #23000 2–22 s queries.
- Worktrees: #17816 shared kept forever; #17813/#24188 merged not cleaned; #23866 cleanup deleted uncommitted nested work; #15541 parallel worktree add timeouts → orphans (serialize!); #24389 removed fresh one.
- Orchestrator.ts 12,509 lines.
- Copy: one MCP endpoint w/ scoped token; prompt-only child context; no escalation; async + merged wake + byte cap; clientRequestId; lazy native forks. Avoid: steering away from native subagents; blocking wait over HTTP; provider switching; deltas as events; soft deletes; heuristic shared worktree cleanup; huge tool descriptions.

## Codex 0.164
- multi_agent stable/ON by default (agents.enabled true) → Markhor's Codex threads can already spawn. Tools spawn_agent, send_input, followup_task, wait, interrupt_agent, list_agents, close_agent. V1 fork_context full copy; V2 fork_turns none|all.
- Child inherits cwd/sandbox/approvals; no per-child worktree (#18969); worktrees desktop-only.
- thread/fork with lastTurnId/beforeTurnId, ephemeral, overrides; experimentalPredictionMode for cache reuse.
- Caching: automatic prefix ≥1024 tok; reads 0.1x on GPT-5.6+, writes 1.25x (30 min) / 2.5x (12 h); session prompt_cache_key; WebSocket incremental + previous_response_id. Long threads ~98% hit (#24704); persistent forks miss (#44716), ephemeral forks fixed (#44862); mid-turn drops #47885; concurrent split #33821.
- Stable app-server: thread/start, fork, resume, list (parentThreadId), read, turn/start, turn/steer, interrupt, compact. No API to spawn native subagent directly or register external child (#34519).
- Issues: runaway #38989 (74 agents, 5.39B tokens), #46023 (242M in 2h44), #35177 swarms despite disabled, #46704 max_depth not enforced; #39808 per-child overhead; #32640 wait resamples every 50s; #37299 stale children re-meter; #55997 Plus quota gone 11 min; #40069 messages not delivered; #46713 history data loss; hooks don't block spawn #49736; parent completes while child pendingInit #36141.
- Markhor action now: parse collabAgentToolCall; cap/disable agents.enabled per run.

## OpenCode v2.0.32 (repo now anomalyco/opencode)
- `subagent` tool (v1 `task`): child session with parentID; fresh context ("You are a subagent..."+prompt); depth default 1; foreground blocks / background synthetic completion message. No concurrency cap. No worktree per child (#49842 proposal). Custom agents with own model/provider.
- Caching: auto cache_control (last tool, first+last system, tail, max 4) for Anthropic routes; children share promptCacheKey/affinity but not prefix → re-billed shared context (#54935). Compaction writes never-read cache (#48542: 1.28M written, 0 read in 7 days). Fork-of-fork miss (#55243).
- Cost: per-session usage events; total excludes subagents (#45417); hidden title/summary calls uncounted (#46371).
- Control: POST /api/session with parentID; prompt with delivery steer|queue; GET ?parentID; events session.created/execution.*/usage.*; interrupt any session.
- Issues: parent not notified on resumed bg child #50751; stalled child hangs parent no timeout #46461; child blocked on unanswered permission #51815; plan mode escalates via general #55814; model override without approval #51071.

## pi (earendil-works/pi)
- System prompt + tools < 1000 tokens; 4 tools default; no date in prompt. MCP overhead measured: Playwright 13.7k tokens, Chrome DevTools 18k (7–9% of context).
- No built-in subagents; official example: child = separate `pi --mode json -p --no-session` process, fresh context, caps 8 parallel / 4 concurrent / 50 KB output per task.
- nicobailon/pi-subagents (~4k★): fresh (worker) or forked (oracle); async default, completion wakes parent, don't poll; depth 2, 64 spawns per run tree; worktree: clean-tree precondition, patch + manifest back, then removed; external-cli runner (stdin prompt, stdout result).
- Caching: initial prompt+tools fixed, later changes as deltas; cache warming at 90% TTL if saving ≥ $0.05; compaction keeps last 20k; children short retention, parent long.
- Issues: forked children still miss parent cache (28 forks wrote 7.4M cache tokens, 14% of day; closed not planned); changing tools mid-run re-billed 156k/193k; dead children stay "running" (need reapers); orphan worktrees.
- Portable to Markhor: fresh-context brief, hard caps, async + push completion, worktree per writer with clean-tree precondition and patch back, pointer + verdict not transcript, never change tools/MCP in resumed session, reapers. Not portable: tiny system prompt, cache warming, tool deltas, compaction control.

## Benchmark design (2026-10-25, proof agent)
- Blockers: V0 not single-agent on Codex (spawning on by default); child usage dropped in all three adapters; V2 needs a delegation prototype; `Usage.input_tokens` means different things per adapter (Codex includes cache reads, Claude excludes; OpenCode unverified) and 5 m / 1 h cache writes are merged.
- Tasks: 36 (30 scored + 6 spare): 12 SWE-rebench Python (post-cutoff), 10 Multi-SWE-bench TS/Rust/Go, 14 private re-broken fixes from Zain's repos, including 4–5 multi-part parallel tasks. Native ARM setup, no Docker; held-out tests applied after the run.
- Metrics from events/journal: accepted, cost per accepted change (ratio of sums, failures included), cache-read share, wall-clock to last run in the tree, children, interventions; missing child usage = unknown → lower bound.
- Stats: paired log-ratio vs V0, task-clustered bootstrap; ~28 tasks × 2 repeats for 80% power at ln 0.7 (assumed sd); promote if estimate ≤ 0.70, CI upper < 1.0, quality gap lower bound > −10 pts. Review question needs ~150 planted severe bugs, McNemar.
- Cost (API-equivalent, uncertain): ~$11 per task-repeat across arms (~16M tokens, ~90% cache reads); pilot 10×1 ≈ $110; full 30×2 ≈ $650 + $60 review set. Subscriptions: record quota %, spread over ~2 weeks.
- Harness: tools/agent-bench via Markhor API, deterministic UUIDv7 ids per (plan, task, arm, repeat, attempt), resumable state files, 45-min cap, 3 concurrent, report as pure function of runs/.

## Markhor delegation design (2026-10-25, design agent; option B as an off-by-default pilot)
- CLI injection: Claude `--mcp-config` (no `--strict-mcp-config`; header via env or 0600 file [U]); flags byte-identical every turn since Markhor starts a process per turn; MCP `initialize` must send no `instructions`. Codex `-c mcp_servers.markhor.url` + `bearer_token_env_var` (verified); tool list fixed at process start. OpenCode: no stable runtime MCP add; a chat with delegation gets its own `opencode serve` with config in env (`OPENCODE_CONFIG_CONTENT`, `{env:VAR}`).
- Tools (3, ~350 chars): `start_agent{name,agent,task≤16k,workspace worktree|same_folder,model?}`, `message_agent{name,text}`, `cancel_agent{name}`. `name` = idempotency key + child title + handle. No status tool (push, don't poll). `same_folder` forced read-only.
- Server: `POST /mcp` on axum, hand-written JSON-RPC, frozen `tools/list` bytes, loopback only; per-run scoped tokens in memory via env; MCP token can never reach /v1. Table `delegations` (v9) with UNIQUE(parent, name), ids pre-minted for idempotent start; approval reuses card UI but not the approvals table (must outlive the turn); auto-allow per chat, server-side. Start steps all converge on retry. Result captured in the same transaction as the child's command end (4 KiB cap + link). Parent woken by ONE queued command per batch (2 s debounce, 12 KiB cap, exactly-once). Caps: depth 1 (≤2), 3 active per parent, 20 per tree, 6 server-wide. No timeout kills a running child.
- Cache: child gets only its first user message (header + task + reference lines); nothing in system prompts; tools fixed from turn 1; turning delegation off later keeps tools registered (server answers "off"); turning on mid-chat warns of one uncached re-read; no keep-alive pings.
- Crate `crates/orchestration`: pure functions (no I/O, no traits), files ≤ 200 lines: delegation-status, delegation-call, delegation-caps, delegation-ceiling, delegation-replay, wake-batch, result-cap, brief-text, mcp-tools-v1, mcp-rpc. contract ← orchestration ← server.
- Size estimate ~3k lines total (orchestration ~900 incl. tests, server ~1,100, contract ~200, adapters ~230, web ~500).
- Tests: crash after each start step → exactly one child/worktree/brief; duplicate/concurrent calls; report + wake exactly once across restart; permission-ceiling property tests (agent can never decide); token 401 after run end; golden `tools/list` bytes; identical adapter args turn 1 vs N.

## T3 source audit (commit 3afb9b3) — rules for Markhor
- Port: loopback MCP endpoint; hash-only per-session tokens; scope = parent's active run; essential delegate fields task/target/isolation/clientRequestId (required); cohort wake planner (batch into a still-queued wake, otherwise new generation; steer only when safe, else queue; never interrupt); one 16 KB budget per wake then pointer; permission ceiling ranks, explicit mode refused if broader, checked again at write time; approvals never routed to the parent; lazy forks.
- Bug rules: #11168 no blocking tools, return id < 1 s; #23175 never rely on parallel client calls; #21772/#24327 a task ends only when the child is idle with no background work, every later child run sends a new completion deduped by run id, no run kind silently excluded; #16184 idempotency via DB unique (parent, operation, clientRequestId) + input hash, never per-credential random namespaces; #23525 never steer agents away from native sub-agents; #22749 children inherit the agent's own sub-agent cache TTL; #10955 native interrupt, keep process, kill only on no ack then reconcile; #15541 serialise `git worktree add` per repo, timeout on no progress, timeout = unknown → inspect, adopt or remove.
- T3 token waste: 61 tools / 25.6k chars (~6.4k tokens) of descriptions; 8.1k chars of instructions injected into every session's system prompt (children too); wakes up to 16 KB; handoffs up to 16k tokens.
- Tests T3 misses: silent waits > 300 s; same key after restart; provider-started runs after result published; concurrent worktree creation; real providers; description size.
- Code metrics (same script both sides): T3 core 108 files / 58.7k lines, median 244, p90 871, max 12,509, 61 files > 200, 63 functions > 100 (longest 1,108); Markhor server 133 / 13.5k, median 93, max 199, 0 files > 200, 2 functions > 100 (longest 123). T3 tests:code 1.37–2.19, Markhor 0.58–0.77. T3 writes run state from 6 files; Markhor one journal writer. T3 mcp ↔ orchestration import each other; Markhor strict DAG. Errors: T3 94 tagged classes but 154 free-text causes, 39 swallows, 22 orDie; Markhor typed OpError/AdapterError/ErrorCode but 77 `Result<_, String>`, 16 swallows.
- Package rules: one owner function per state machine with enum + transition test; no String errors (rejection vs infrastructure vs bug); functions ≤ 60 lines, nesting ≤ 3; crash/restart test per delivery path before merge; size test for tool descriptions and injected text.
