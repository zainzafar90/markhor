# Orchestration pilot: pilot-r4

Built from 40 runs (latest update 2026-10-25T02:02:39.272Z), prices dated 2026-10-25, bootstrap seed 20261025. Written by `tools/agent-bench` from its stored runs.

## Arms

| Arm | Accepted | Infra failed | Capped | Median active min | Median first text s | Cost | Cost lower bound | Cost per accepted | Unknown / legacy usage runs | Mean turns | Approvals / questions |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| single-claude | 9 / 10 | 0 | 0 | 3.5 | 25.8 | $8.37 | $8.37 | $0.93 | 0 / 0 | 1.0 | 112 / 0 |
| single-codex | 8 / 10 | 0 | 0 | 2.3 | 2.9 | $2.58 | $2.58 | $0.32 | 0 / 10 | 1.0 | 62 / 0 |
| handoff | 9 / 10 | 0 | 0 | 3.3 | 27.5 | $8.07 | $8.07 | $0.90 | 0 / 10 | 2.0 | 76 / 0 |
| review | 9 / 10 | 0 | 0 | 4.5 | 25.8 | $11.88 | $11.88 | $1.32 | 0 / 10 | 3.0 | 152 / 1 |

## Paired against the single-agent baselines

**The pilot never promotes an arm.** It can only stop one: an arm stops when its cost per accepted change is above 0.95x a baseline's and its active time above 0.85x. `review` is descriptive only: 10 tasks cannot judge it. "Margin" says whether the 95% interval already shows the promotion margin (upper bound ≤ 0.70 for cost per accepted, or ≤ 0.70 for time with spend ≤ 1.25, and an acceptance-rate difference whose lower bound is ≥ 0); it is information for the full run, not a promotion. Any interval that includes a quality loss is "not proven".

| Comparison | Pairs | Cost per accepted ratio (95% CI) | Spend ratio (95% CI) | Active time ratio (95% CI) | Accepted rate difference (95% CI) | Margin | Pilot verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| single-claude vs single-codex | 10 pairs / 10 tasks (0 cost unknown) | 2.88 (2.05–4.08) | 3.24 (2.42–4.62) | 2.02 (1.57–2.65) | +10 pts (+0 to +30): no loss proven | not proven | **stop**: cost per accepted ratio 2.88 > 0.95 and time ratio 2.02 > 0.85 |
| single-codex vs single-claude | 10 pairs / 10 tasks (0 cost unknown) | 0.35 (0.24–0.49) | 0.31 (0.22–0.41) | 0.49 (0.38–0.64) | -10 pts (-30 to +0): not proven | not proven | **continue**: not stopped by the pilot rule; the pilot never promotes |
| handoff vs single-claude | 10 pairs / 10 tasks (0 cost unknown) | 0.96 (0.80–1.19) | 0.96 (0.79–1.19) | 0.95 (0.83–1.21) | +0 pts (+0 to +0): no loss proven | not proven | **stop**: cost per accepted ratio 0.96 > 0.95 and time ratio 0.95 > 0.85 |
| handoff vs single-codex | 10 pairs / 10 tasks (0 cost unknown) | 2.78 (2.16–3.55) | 3.13 (2.63–4.05) | 1.93 (1.41–2.78) | +10 pts (+0 to +30): no loss proven | not proven | **stop**: cost per accepted ratio 2.78 > 0.95 and time ratio 1.93 > 0.85 |
| review vs single-claude | 10 pairs / 10 tasks (0 cost unknown) | 1.42 (1.22–1.67) | 1.42 (1.22–1.67) | 1.59 (1.28–1.94) | +0 pts (+0 to +0): no loss proven | not proven | **descriptive only**: review cannot be judged from a 10-task pilot |
| review vs single-codex | 10 pairs / 10 tasks (0 cost unknown) | 4.09 (2.87–6.00) | 4.61 (3.43–6.71) | 3.21 (2.63–4.02) | +10 pts (+0 to +30): no loss proven | not proven | **descriptive only**: review cannot be judged from a 10-task pilot |

Secondary view, geometric mean of per-pair ratios (pairs with zero or unknown values left out):

| Comparison | Cost ratio (95% CI) | Active time ratio (95% CI) |
| --- | --- | --- |
| single-claude vs single-codex | 3.58 (2.52–5.33) | 2.31 (1.61–3.58) |
| single-codex vs single-claude | 0.28 (0.19–0.40) | 0.43 (0.28–0.62) |
| handoff vs single-claude | 1.06 (0.91–1.21) | 0.97 (0.79–1.26) |
| handoff vs single-codex | 3.78 (2.75–5.45) | 2.24 (1.51–3.57) |
| review vs single-claude | 1.41 (1.22–1.65) | 1.52 (1.29–1.82) |
| review vs single-codex | 5.04 (3.79–7.09) | 3.52 (2.53–5.44) |

## Runs

| Task | Arm | Repeat | Attempt | Result | Active min | Cost | Models | Sub-agents off accepted | Infra error |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| packaging-unbounded-bounds | handoff | 0 | 0 | accepted | 5.2 | $0.61 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| packaging-unbounded-bounds | review | 0 | 0 | accepted | 2.4 | $0.44 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| packaging-unbounded-bounds | single-claude | 0 | 0 | accepted | 2.0 | $0.38 | claude-opus-5-5 | true |  |
| packaging-unbounded-bounds | single-codex | 0 | 0 | accepted | 0.6 | $0.08 | gpt-6.1-sol | true |  |
| remeda-zip-data-last-empty | handoff | 0 | 0 | accepted | 1.2 | $0.45 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| remeda-zip-data-last-empty | review | 0 | 0 | accepted | 3.4 | $0.55 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| remeda-zip-data-last-empty | single-claude | 0 | 0 | accepted | 2.1 | $0.48 | claude-opus-5-5 | true |  |
| remeda-zip-data-last-empty | single-codex | 0 | 0 | tests_failed | 0.2 | $0.03 | gpt-6.1-sol | true |  |
| semver-less-prerelease | handoff | 0 | 0 | accepted | 1.2 | $0.35 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| semver-less-prerelease | review | 0 | 0 | accepted | 1.2 | $0.40 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| semver-less-prerelease | single-claude | 0 | 0 | accepted | 0.9 | $0.35 | claude-opus-5-5 | true |  |
| semver-less-prerelease | single-codex | 0 | 0 | accepted | 0.7 | $0.07 | gpt-6.1-sol | true |  |
| markhor-empty-query-number | handoff | 0 | 0 | accepted | 2.5 | $0.67 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-empty-query-number | review | 0 | 0 | accepted | 3.5 | $0.69 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-empty-query-number | single-claude | 0 | 0 | accepted | 3.1 | $0.60 | claude-opus-5-5 | true |  |
| markhor-empty-query-number | single-codex | 0 | 0 | accepted | 1.2 | $0.19 | gpt-6.1-sol | true |  |
| markhor-markdown-cache-prefix | handoff | 0 | 0 | accepted | 4.1 | $0.64 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-markdown-cache-prefix | review | 0 | 0 | accepted | 10.0 | $1.01 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-markdown-cache-prefix | single-claude | 0 | 0 | accepted | 5.0 | $0.56 | claude-opus-5-5 | true |  |
| markhor-markdown-cache-prefix | single-codex | 0 | 0 | accepted | 3.1 | $0.32 | gpt-6.1-sol | true |  |
| markhor-open-chat-worktree | handoff | 0 | 0 | accepted | 3.3 | $0.75 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-open-chat-worktree | review | 0 | 0 | accepted | 9.3 | $1.36 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-open-chat-worktree | single-claude | 0 | 0 | accepted | 3.8 | $0.59 | claude-opus-5-5 | true |  |
| markhor-open-chat-worktree | single-codex | 0 | 0 | accepted | 3.1 | $0.31 | gpt-6.1-sol | true |  |
| markhor-queued-placement | handoff | 0 | 0 | accepted | 6.2 | $1.35 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-queued-placement | review | 0 | 0 | accepted | 11.3 | $3.30 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-queued-placement | single-claude | 0 | 0 | accepted | 6.7 | $2.21 | claude-opus-5-5 | true |  |
| markhor-queued-placement | single-codex | 0 | 0 | accepted | 2.3 | $0.34 | gpt-6.1-sol | true |  |
| markhor-reconcile-every-boot | handoff | 0 | 0 | accepted | 3.4 | $0.84 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-reconcile-every-boot | review | 0 | 0 | accepted | 4.5 | $1.07 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-reconcile-every-boot | single-claude | 0 | 0 | accepted | 3.5 | $0.80 | claude-opus-5-5 | true |  |
| markhor-reconcile-every-boot | single-codex | 0 | 0 | accepted | 2.5 | $0.29 | gpt-6.1-sol | true |  |
| markhor-reconcile-session-id | handoff | 0 | 0 | accepted | 7.3 | $1.80 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-reconcile-session-id | review | 0 | 0 | accepted | 9.2 | $2.03 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-reconcile-session-id | single-claude | 0 | 0 | accepted | 8.6 | $1.86 | claude-opus-5-5 | true |  |
| markhor-reconcile-session-id | single-codex | 0 | 0 | accepted | 3.3 | $0.69 | gpt-6.1-sol | true |  |
| markhor-scroll-follow | handoff | 0 | 0 | tests_failed | 3.1 | $0.62 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-scroll-follow | review | 0 | 0 | tests_failed | 7.7 | $1.04 | claude-opus-5-5, gpt-6.1-sol | true, true |  |
| markhor-scroll-follow | single-claude | 0 | 0 | tests_failed | 3.6 | $0.55 | claude-opus-5-5 | true |  |
| markhor-scroll-follow | single-codex | 0 | 0 | tests_failed | 2.7 | $0.25 | gpt-6.1-sol | true |  |

## Method

- Every run opens the task's project through `POST /v1/projects/open`, works in its own worktree chat, and is graded in a fresh clone of the task's base commit: setup, the run's patch, the held-out tests, then the test command. Setup failures are infrastructure failures; a patch that does not apply or failing tests are rejections.
- Time is active time: for each turn, command accepted to that run's end, summed over the run tree. Setup and grading are left out. Cost sums every `run.usage` in the tree at the dated prices in `prices.json`; any unknown token count or price makes the cost unknown, and the lower bound counts the known part only.
- Pairs are graded runs of the arm and a baseline on the same task and repeat. The primary statistics are ratios of sums over the pairs: cost per accepted change (all runs' cost, failures included, over accepted changes), spend, and active time; plus the difference in acceptance rate. 95% intervals come from a bootstrap that resamples tasks, keeping a task's repeats together (repeats are not independent tasks). Geometric means of per-pair ratios are a secondary view only.
- The pilot never promotes; it can only stop an arm (cost per accepted ratio > 0.95 and time ratio > 0.85). Promotion needs the full run and the rule in `docs/research/2026-10-25-orchestration-decision.md`, with the margin proven by the interval's upper bound and no quality loss inside the interval.
- `review` reviews the `single-claude` run of the same task and repeat, then gives that chat one fix turn.
