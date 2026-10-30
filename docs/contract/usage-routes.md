# Models, limits and usage routes

The contract for the model picker and the usage/limits views. Types live in
`crates/contract/src/{model-list,usage-limits,usage-summary,chat-settings}.rs` and
`apps/web/src/contract/{model-list,usage-limits,usage-summary,chat-settings}-contract.ts`; every shape has a golden
fixture in `crates/contract/fixtures/` (`reply-models`, `reply-usage-limits`, `reply-usage-summary`, `reply-chat-usage`,
`event-usage-limits-observed`, `chat-settings`, `reply-chat-settings`). Route rules are the ones in
[phase4-routes.md](phase4-routes.md): `/v1`, auth, `ErrorReply`, `deny_unknown_fields`.

## Routes

| Method and path | Body | Reply | Errors |
| --- | --- | --- | --- |
| `GET /models?harness=` | none | `ModelsReply` (200) | `invalid` (unknown harness), `unsupported` (not enabled) |
| `POST /conversations/{id}/settings` | `ChatSettings` | `ChatSettingsReply` (200) | `invalid`, `not_found` |
| `GET /usage/limits` | none | `LimitsReply` (200) | `persistence_failed` |
| `GET /usage/summary?range=` | none | `UsageSummaryReply` (200) | `invalid` (missing or unknown range) |
| `GET /conversations/{id}/usage` | none | `ChatUsageReply` (200) | `invalid` (bad id), `not_found` |

## Models

- One `AgentModels` per enabled agent, in enabled order; `harness` absent or empty means all.
- `source`: `agent` (the agent's own list call), `static` (a list shipped in the adapter), `cache` (the probe failed
  or timed out; this is the last good list and `problem` says why). `fetched_at` is when the agent answered; null
  for a static list. Both `source` and `models` are null when nothing was ever listed (`problem` says why); never
  an empty guess.
- Lists stay in memory for 10 minutes (lost on restart). Each probe has a hard 5 s deadline and never fails the
  route. One probe per agent at a time; parallel requests wait for it.
- `efforts` null means the agent does not say which effort levels the model takes.
- **Claude:** static list in `crates/adapter-claude/src/model-list.rs`: `default` plus the `--model` aliases found in
  the 2.1.310 binary (`fable`, `opus`, `sonnet`, `haiku`, `fable[1m]`, `opus[1m]`, `sonnet[1m]`, `opusplan`) and the
  `--effort` levels from `claude --help`. `ANTHROPIC_MODEL` and `ANTHROPIC_DEFAULT_{FABLE,OPUS,SONNET,HAIKU}_MODEL`
  / `_MODEL_NAME` (read from the server's environment, which the agent inherits) only relabel entries.
  `availableModels` is a settings-file allowlist, not an env var; Markhor does not read settings files, so it is not
  applied.
- **Codex:** a short-lived `codex app-server` (in the server's home folder): `initialize`, `initialized`, then
  `model/list` paged by `nextCursor` (at most 20 pages), then the process group is killed. `id` is the model slug
  `turn/start` takes, `label` is `displayName`, `is_default` is `isDefault`, `efforts` are
  `supportedReasoningEfforts[].reasoningEffort`; hidden models are skipped.
- **OpenCode:** only if the adapter's shared server is already running: `GET /api/model` (enabled models) and
  `GET /api/model/default`. `id` is `providerID/id`, as turns take it; `efforts` are the variants'
  `settings.reasoningEffort` (Markhor cannot select a variant yet). No server: unknown, nothing is started.

## Chat default model

- `ChatSettings` is `{ subagents?, default_model? }`; null or absent fields stay unchanged; both null is `invalid`.
- `default_model` is 1 to 128 of `A-Z a-z 0-9 . _ : / @ [ ] -` and never starts with `-` (it becomes an agent argv
  value); `default` means the agent's own default. It is not checked against the models list (lists go stale).
- The value sticks across turns: each accepted command snapshots it unless `settings.model` overrides that command;
  commands already queued keep their snapshot.
- `GET /conversations` carries each chat's current `default_model` on `ConversationSummary`, so a client knows it on
  load; the `conversation.settings_changed` event refreshes that list on other open clients.
- Same values again: `replayed: true`, no event. A change after the chat's first run sets `uncached_reread: true`
  (the next turn misses the agent's prompt cache once). The reply carries both current values.

## Limits

- `LimitsReply.agents` has one entry per enabled agent; `latest` null means never observed. `source` (added
  after v11, always sent) says why: `reported` (the agent reports limits; none seen yet) or `unsupported` (it never
  will). It comes from the adapter's `limits_source()`: Claude and Codex `reported`; OpenCode and Pi `unsupported`
  (the trait default). A client must read a missing `source` as unknown, not unsupported. Unknown numbers stay
  null, never 0. `used_fraction` is 0..1 (an agent reading above 1 is stored as 1); `resets_at` is RFC 3339 UTC.
- Readings merge per agent: a window an update omits keeps its last value, and `plan` null keeps the last plan.
  The merged state is journaled as `usage.limits_observed` and kept in `usage_limits` (one row per agent). An update
  that changes nothing within 60 s of the stored reading is not journaled.
- **During turns:** Claude stream-json `rate_limit_event` frames; Codex `account/rateLimits/updated` notifications.
  A Claude frame with no utilization and no reset (for example `{"status":"allowed","rateLimitType":"five_hour"}`)
  carries nothing measurable and is dropped.
- **On demand:** each `GET /usage/limits` first asks every agent whose last probe attempt is 5 minutes old or more
  (answered or not; held in memory). Codex only: `account/read` then `account/rateLimits/read`
  (`excludeResetCreditDetails: true`) on a short-lived app-server, 5 s deadline. The reply is what is stored after
  that. Claude has no read-only limits call that Markhor uses (no OAuth usage endpoint, no credential files).
- Window ids: Claude `five_hour`, `seven_day`, `seven_day_opus`, `seven_day_sonnet`, `seven_day_overage_included`,
  `overage` (unknown names keep their id as label). Codex `<limitId>:primary` / `<limitId>:secondary` (limitId
  defaults to `codex`), labelled from `windowDurationMins` (300 is "5-hour", 10080 "Weekly"), prefixed with
  `limitName` for buckets other than `codex`. Codex `planType` `unknown` reads as null; `account/read`'s plan wins.

## Usage summary

- `range` is `day`, `week` or `month`: rolling 1, 7 or 30 days ending now; `since` echoes the cutoff.
- Counts runs whose `run.started` is at or after `since`, per agent (the chat's harness) and per model. Each run's
  last `run.usage` event supplies its `run` delta; `session` totals are never summed.
- A run with no usage event or a null `run` adds to `runs` and `unknown_runs`, not to `counts`. Per model, the
  run's `models[].run` is used; a model whose own `run` is null is unknown for that model; with no `models` the run
  counts for the `run.started` model.
- `counts` sums known runs with `TokenCounts.plus`: a field unknown in any run is null in the sum. `counts` is null
  when no run was known. No prices: the client prices with its own dated table.
- `partial_runs` (added after v11, always sent, on agents and models) counts runs that were summed but whose usage
  says `completeness: children_unknown`: sub-agent tokens are missing, so `counts` is a lower bound whenever
  `partial_runs` or `unknown_runs` is above 0. A run in `unknown_runs` is never also in `partial_runs`. A client must
  read a missing `partial_runs` as unknown, not 0.

## Chat usage

- `ChatUsageReply` is `{ environment_id, conversation_id, runs, unknown_runs, partial_runs, counts }`, summed exactly
  like one summary row, over every run of that chat that has a `run.started` event (no time range).
- One query per request, all indexed: the chat's `user_text` blocks (primary key prefix), their `command_states`
  row, then `journal_by_type` lookups for `run.started` and the last `run.usage`. No journal scan; a query-plan test
  in `crates/server/src/usage/chat-usage-tests.rs` keeps it so. No new index, no schema change.
- No polling: the web refetches it when a `run.ended` event arrives for that chat, and only while it is shown.

## Events

| Type | `conversation_id` | `data` |
| --- | --- | --- |
| `usage.limits_observed` | null | `UsageLimits` (`harness`, merged `windows`, `plan`, `observed_at`) |
| `conversation.settings_changed` | the chat | `{ subagents, default_model }` (whole new state) |

- `markhor rebuild` replays both: limits rebuild `usage_limits`; created and settings events rebuild `subagents` and
  `default_model`. Checked by `crates/server/tests/rebuild-parity.rs`.

## Storage (schema v11)

`usage_limits (harness PRIMARY KEY, limits JSON)` and index `journal_by_type (type, run_id)` (summary scans and the
per-run usage lookup). The v11 migration adds `default_model` to stored `conversation.settings_changed` events from
the chat's row (it could not change before v11). DDL: `crates/server/src/store/store-schema-limits.rs`.

## Verified shapes

- Claude Code 2.1.310 binary schema: `{ type: "rate_limit_event", rate_limit_info, uuid, session_id }`;
  `rate_limit_info` has `status` (`allowed` | `allowed_warning` | `rejected`), optional `resetsAt` (Unix seconds),
  `rateLimitType`, `utilization`, and `unifiedWindows.{five_hour,seven_day,seven_day_overage_included}` with
  `utilization` and `resetsAt` (marked `@internal`).
- Codex 0.164.0 `app-server generate-json-schema`: `model/list` (`ModelListParams` / `ModelListResponse`),
  `account/read` (`GetAccountResponse`, `account.planType`), `account/rateLimits/read`
  (`GetAccountRateLimitsResponse`: `rateLimits`, `rateLimitsByLimitId`), notification `account/rateLimits/updated`
  (sparse `RateLimitSnapshot`: `primary` / `secondary` `{ usedPercent, windowDurationMins, resetsAt }`).
- OpenCode 2.0.32 binary: `GET /api/model` returns `{ data: [Model.Info], location }` (`id`, `providerID`,
  `name`, `enabled`, `variants[].settings.reasoningEffort`), `GET /api/model/default` `{ data, location }`.
- **Live, read-only, 2026-10-25 on the Mac:** Codex 0.164.0 `model/list` (one page, 7 models), `account/read`
  (`chatgpt`, `planType`) and `account/rateLimits/read` (`resetsAt` is Unix seconds: about 5.7 days ahead for a
  10080-minute window); OpenCode 2.0.32 `opencode serve` `GET /api/model` and `/api/model/default`. No prompt was
  sent. Not seen live: a Claude `rate_limit_event` with utilization (needs a prompt), a Codex
  `account/rateLimits/updated` notification (only during turns), and any probe through the Markhor server itself.
