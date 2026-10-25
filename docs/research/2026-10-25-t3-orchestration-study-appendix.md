# Appendix: T3 issues on orchestration and switching

Companion to [the study](2026-10-25-t3-orchestration-study.md). Read with `gh` on pingdotgg/t3code, 2026-10-25,
read-only, by a helper agent. Summaries say what the reporter says; maintainer notes are marked. Dates are creation
dates (2026). Most issues are later than the code read (`65731f9`, 2026-10-03).

## The two cited in our decision doc

- **#23525** (open, 10-22). Same workflow and prompt: v0.1.0, 19 native subagents, 1h13m, 13% of the weekly Codex
  allowance (123M tokens); v0.1.1, 56 `delegate_task` children, 2h48m, 37% (432M). Codex CLI alone: 18 subagents,
  1h17m, 12% (104M). The reporter blames an injected rule that prefers `delegate_task` whenever options are inherited
  (that rule's wording is not in the code read; at `65731f9` the rule says to use `delegate_task` "when native tools
  cannot, including for same-provider work", `apps/server/src/provider/T3OrchestrationInstructions.ts:9`). No fix linked.
- **#22749** (closed, 10-21). `delegate_task` Claude children got a 1-hour cache TTL vs 5 minutes for native ones:
  $110.52 vs $95.86 on one workload. Fleet data (353 child sessions) said forcing 5 m costs 9.5% more. Fixed by PR
  #22841: children follow Claude Code's `subagentPromptCacheTtl`.

## Switching and handoff context

| # | State | Date | What is reported |
|---|---|---|---|
| 3797 | closed | 07-08 | Feature request: switch provider/model mid-conversation with a transcript handoff |
| 10967 | closed | 09-09 | Thread doesn't allow a provider swap |
| 10414 | closed | 09-06 | Switching Codex accounts: active-writer error, context lost after restart (dup of #8259) |
| 22748 | open | 10-21 | `provider.switch` on a running thread kills the turn; an orchestrator moving workers failed every running thread in ~150 ms. Fix PR #22754 refuses disruptive switches during a turn |
| 23086 | open | 10-21 | Switching back to Claude resumed an older, bigger native session: ~122k to ~554k context, full cache write, no warning before sending |
| 22636 | open | 10-21 | Each provider keeps its own conversation; switching back to a full one fails "Insufficient context allowance" |
| 22407 | open | 10-20 | Codex to Claude ACP fails "Insufficient context allowance"; cumulative token totals treated as occupancy |
| 23142 | open | 10-21 | Budget counts 1 byte as 1 token (3-4x too high); ACP agents default to a 128k window. Maintainer couldn't verify |
| 22637 | closed | 10-21 | Fullness overestimated when the provider reports no usage |
| 20166 | closed | 10-16 | Switching back to Cursor or Grok fails: no context window reported |
| 12929, 12931 | closed | 09-21 | Pi resume fails "Insufficient context allowance" with no switch at all |
| 15997 | open | 10-05 | Handoff after a usage limit wedges both Antigravity instances |
| 22198 | open | 10-20 | A ~553k Claude thread wedged: stale pending handoff forces a fresh session, the handoff exceeds budget, `/compact` has nothing to compact |
| 23820 | open | 10-22 | Handoffs serialize command output that can't fit the budget |
| 21704 | open | 10-19 | Merged handoffs rank an older pending handoff's items as newer than the latest turn |
| 23881 | open | 10-22 | Handoff after an interrupt triggers a model safeguard block |
| 24305 | open | 10-24 | Android thread blank after a Claude-to-Codex switch while turns complete on the server |
| 17164 | closed | 10-08 | Resuming a usage-limited thread after a model switch continues on the old model |
| 22577 | open | 10-21 | A queued delegated-task completion reverts a model change made while it waited |
| 22457 | open | 10-20 | Older queued agent messages switch the thread back to an account the user left |

## Duplicates, lost results, stuck runs

| # | State | Date | What is reported |
|---|---|---|---|
| 11168 | open | 09-11 | `delegate_task` wait dies at the client's ~5 min limit with no taskId; the agent re-dispatches a second child |
| 16184 | open | 10-05 | `clientRequestId` retries duplicate work after restart (request namespace is random and in memory) |
| 24327, 24297, 21837 | open | 10-24, 10-24, 10-19 | A delegated child's final result is lost or stale |
| 21772 | open | 10-19 | Parent never told when a child's provider-started run ends |
| 24059 | open | 10-23 | After restart every in-flight run resumes at once (load average 339/623/898); loop guard misses a 22-minute crash loop |
| 15197 | open | 10-03 | Claude run stays "running" after the CLI reported success; Stop doesn't recover (~1 in 120 runs) |
| 22422 | open | 10-20 | Codex thread runs forever after the app-server dies |
| 24743 | open | 10-25 | Run never settles after a Codex error during a steer; queue blocked |
| 24222 | open | 10-23 | After restart the old Claude process (parent PID 1) runs beside a new one on the same session |
| 20343 | open | 10-16 | Sending to another Claude instance leaves the old process running unseen |
| 24498 | open | 10-24 | Cursor thread never recovers after restart ("already has active run") |
| 22423 | open | 10-20 | Input sent around a provider crash is lost or overtaken |
| 24335 | open | 10-24 | A user message can become a later run than an agent message sent after it |

## Delegation, MCP and cost

| # | State | Date | What is reported |
|---|---|---|---|
| 23006 | open | 10-21 | MCP tools fail `parent_not_active` after a handoff, notification turn or question |
| 16565 | open | 10-06 | MCP token keeps the old provider after switching back; `delegate_task` fails |
| 18852 | closed | 10-12 | MCP tools say "Authentication required" after switching providers back and forth |
| 17099 | open | 10-08 | Claude background subagents stay Running when the wake runs on another provider |
| 17932 | closed | 10-10 | Thread-bound scheduled task keeps firing on the old provider after a switch |
| 10955 | open | 09-09 | Every Stop kills and resumes the Claude CLI, rewriting the full prompt cache |
| 24649 | open | 10-25 | Claude 5 h limit drains ~1.6-1.7x faster via the Agent SDK than the TUI; maintainer says it's on Anthropic's side |

## Queue and steer

#15708, #23948 (steer behind a running command dropped or silent), #23271 (steer refused in start and completion
gaps), #22531 (startup steer overtakes the opening prompt), #24137, #14566, #24227 (messages during compaction queued,
misordered or lost), #21705 (another account's success releases work held by a usage limit; maintainer confirmed).
