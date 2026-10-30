# T3 Code feature inventory vs Markhor

2026-10-25, T3 @3afb9b3 (nightly 0.1.3) vs Markhor main 15db5fe. Full detail was in the agent report; this keeps what
drives Markhor's plan.

## Zain's three

- **Command palette (T3):** ⌘K with modes command / files / content; actions + recent threads by default; threads
  (title, branch, PR, project), projects, settings; message hits from FTS5 appended last so rows never jump; frecency
  boost, last pick per query boosted 3 weeks; `>` limits to actions; submenus (new thread in…, add/clone project,
  theme). Markhor: partial (⌘K searches message text only).
- **Model picker (T3):** Codex models from app-server `model/list` (paged); Claude from a static manifest refreshed
  from GitHub (drifts: #13875, #24214); provider rail with favorites and search; locked to one provider family once a
  thread starts; effort/traits. Markhor: partial (agent `<select>`, `settings.model` already in the contract).
- **Usage and limits (T3):** Claude live `rate_limit_event` frames in stream-json (utilization 0–1) plus an
  experimental SDK usage call and an unofficial OAuth endpoint (reads credentials; avoid); Codex `account/read`,
  `account/rateLimits/read` (primary/secondary windows, reset credits) and `account/rateLimits/updated`; cost estimated
  from local histories priced with LiteLLM's table. Probes ≥ 5 min apart, own deadline (#7231). Show "unknown", never 0.
  Markhor: partial (per-run usage recorded, never shown).

## Cheap for Markhor

S: show recorded usage; capture Claude `rate_limit_event`; pin chats; browser notifications.
M: palette; model picker (models route per agent); Codex limits; go-to-file (`git ls-files`); snooze/settle;
rebindable keys. Phase 5/6: cost views from the price table, sub-agent panel, handoff, terminal, preview, file
editor, scripts, context meter, diff line comments, PR review.

## T3 pains to avoid

Storage write amplification (#19105, #21120, #5110), WAL > 32 MB freezing writes (#23482), missing index freezes
(#21578), unpruned checkpoint refs (#24083), cleanup deleting dirty or waiting worktrees (#23866, #24389), memory
blowups (#2767, #13610), unbounded terminal queues (#18428), one slow probe killing a session (#7231), silent
breakage on undocumented usage endpoints (#15364, #24114).
