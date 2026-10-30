# Phase 5 orchestration: decision

2026-10-25. Research by six parallel readers (Claude Code, Codex, OpenCode, T3 Code, pi, other tools plus published
evidence; GitHub repos, docs and issues), a draft by the integrator, then an adversarial review by Codex
(`gpt-6.1-sol`, max effort, read-only). Zain's rule: orchestration is optional, and only what wins by a large margin
ships as more than a pilot.

## Decision

**No general orchestrator now.** Nothing in the evidence proves a large win for Markhor. Phase 5 is, in order:

1. **Fix today's blind spots (needed regardless).**
   - Codex spawns its own sub-agents by default and Markhor neither shows nor limits them
     (`crates/adapter-codex/src/launch.rs`, `wire.rs`; `items.rs` ignores collaboration items).
   - Claude's child agents are dropped from the transcript (`crates/adapter-claude/src/normalize.rs`, frames with
     `parent_tool_use_id`).
   - OpenCode children are tracked for permissions and questions, but their output and usage are suppressed.
   - Ship: a per-chat sub-agent policy with an **enforced off** mode, child activity visible in the transcript, and
     usage that says "unknown" when children's usage is missing, never a wrong total. Caps are advertised only where
     the agent really enforces them.
2. **Pilot two optional, user-triggered features.**
   - **Handoff (E):** send a plan or brief from one chat to a new chat on another agent, for example Claude plans and
     Codex implements. A bounded brief, the target in its own worktree, no autonomous delegation, no MCP.
   - **Fresh review (C, one recipe):** a read-only review chat on a chosen agent that sees the task, a pinned snapshot
     of the change (including dirty and untracked files) and the surrounding code, never the author's transcript.
     Evaluate Codex's built-in `review/start` before building anything new.
3. **Promote only measured winners** (rule below). Defer model-driven delegation (B), best-of-n, batch scheduling and
   automatic fix loops. Cut swarms and agent teams (D).

## Promotion rule

30 paired, representative tasks first, more until confidence intervals settle. Fixed versions, models, effort and
snapshots; cold and warm runs; count failures, human triage, merging and rework. A feature becomes a default only with:
- **≥ 30% lower cost per accepted change**, or **≥ 30% faster completion with ≤ 25% more spend**, and no quality loss;
- for review: **≥ 30% fewer confirmed severe bugs escaping with ≤ 25% more total cost**, compared against self-review,
  fresh same-model review and cross-model review.
None of the options has met this yet.

## Options considered

| Option | What it is | Verdict |
|---|---|---|
| A | Govern each agent's own sub-agents: show, cap, meter | Partly: visibility and an off switch now; caps only where enforced |
| B | Markhor MCP tool for model-driven delegation across agents (T3-style) | Deferred: large surface, unproven vs handoff |
| C | User-triggered recipes: fresh review, best-of-n, parallel tasks | Pilot review only; the rest deferred |
| D | Swarms, agent teams, negotiating agents | Cut |
| E | Explicit handoff to another agent | Pilot |

## Evidence that shaped it (details and links in the research notes)

- **Native sub-agents differ.** Claude forks reuse the parent's cache and fresh children don't. Codex fixed cache
  affinity only for ephemeral forks (openai/codex PR #44862, issue #44716). OpenCode children share routing affinity
  but not the prefix.
- **Runaway spawning is real** (openai/codex #38989, #46023; anthropics/claude-code #66023, #68110), though recorded
  tokens are mostly cached input, not all billed at full price.
- **T3 Code:** forcing its orchestrator over native sub-agents went from 123M to 432M tokens and 1h13 to 2h48 on one
  workflow (pingdotgg/t3code #23525). It's an uncontrolled report, not proof that MCP costs that much. T3's
  orchestrator is 12.5k lines with a long tail of lifecycle bugs: lost results, double dispatch, orphans.
- **Multi-agent research** (Kim et al. 2025): +81% on parallelisable tasks, −39–70% on sequential ones. Not a coding
  benchmark. Claude agent teams: about 7× tokens in plan mode.
- **Best-of-n + tests + a scoring model:** about +7 points on SWE-bench Verified (Anthropic, Claude 4). A human picking
  side by side is not that system.
- **Fresh reviewer:** about 2 bugs per PR, 58% severe (Cognition 2026), with no controlled comparison to self-review.
- **Billing:** Anthropic paused the June 2026 Agent SDK credit change. Subscription `claude -p` still draws on plan
  limits, per Anthropic's support article as cited in Codex's review; not yet read first-hand.

## Cache rules Markhor enforces from now on

- Keep session IDs and working folders stable; freeze tool and MCP schemas and their order within a session.
- Append briefs and results; never rewrite earlier history or put changing status into the system prompt.
- Record model, config and version changes, and warn before a cache-breaking change. Never switch providers silently.
- Prefer native interrupt; keep the kill fallback plus unknown-outcome reconciliation.
- Choose cache TTLs from measured hit gaps, not child lifetime (T3 #22749: one workload showed 1 h about 15% dearer;
  fleet data showed forcing 5 m about 9.5% dearer).
- Report uncached input, cache writes, cache reads and output separately. Missing child usage is "unknown", and
  inclusive totals are never double counted.

## Confidence

Corrections to the draft: high (Codex 93%). Benefit margins: unmeasured; no live cache benchmark has been run.
