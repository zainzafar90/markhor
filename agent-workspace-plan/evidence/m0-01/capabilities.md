# Native capability inventory

Observed from pinned sources/types on 2026-10-23. All 45 entries have
`live_tested=false`; every runtime `result` remains `unknown`. `documented=true`
means a route/type exists, not that Markhor may use it or it satisfies every
invariant. The adapter matrix carries per-entry limits and these evidence links.

## Claude Code 2.1.309 / candidate TS SDK 0.3.309

Source: [SDK declarations/package pin](schema-pins.json),
[sessions](https://code.claude.com/docs/en/agent-sdk/sessions),
[user input](https://code.claude.com/docs/en/agent-sdk/user-input),
[CLI](https://code.claude.com/docs/en/headless).
The SDK is uninstalled and its auth route gated; CLI parity remains unproven.

| Matrix key | Documented surface / explicit limit |
|---|---|
| start | Native CLI print mode / SDK `query`, retaining native loop |
| structured_stream | `SDKMessage`, `stream_event`, `includePartialMessages` |
| native_session_id | `session_id`; explicit `--session-id` / SDK session references |
| native_resume | Explicit session `resume`; not “latest”; native files/config required |
| terminal_turn_evidence | `SDKResultMessage`, `SDKResultSuccess/Error`; outcome flags matter |
| approval | `canUseTool`; auto-approved/denied cases differ |
| user_question | `AskUserQuestion` / user-input callback; exact live request required |
| cancel | Streaming `Query.interrupt()`; completion/queued survivors require probes |
| steer | Unknown against Markhor's expected active-turn identity contract |
| native_history_query | TS `getSessionMessages` with dir/limit/offset; not event replay |
| native_event_replay | Unknown for durable missed-event replay |
| child_visibility | Partial parent/tool/task events; not complete process-tree visibility |
| model_switch | `Query.setModel()` for subsequent responses; streaming only |
| native_fork | `forkSession()` / `Options.forkSession`; compatibility untested |
| usage_metrics | Result usage/modelUsage/cost estimates; not authoritative billing |

## Codex 0.164.0

Source: [pinned generated schema hashes](schema-pins.json) and
[app-server docs](https://learn.chatgpt.com/docs/app-server). Default exports were
generated without `--experimental`; no handshake or thread was started.

| Matrix key | Documented surface / explicit limit |
|---|---|
| start | `thread/start`, `turn/start` |
| structured_stream | JSON-RPC notifications, item/delta lifecycle |
| native_session_id | Thread ID distinct from turn ID |
| native_resume | `thread/resume`; restart/native-store probes pending |
| terminal_turn_evidence | `turn/completed` status completed/failed/interrupted |
| approval | Command/file/permission approval server requests |
| user_question | `item/tool/requestUserInput` |
| cancel | `turn/interrupt`; response is not final completion |
| steer | `turn/steer` requires `expectedTurnId` |
| native_history_query | `thread/read`, `thread/turns/list`, `thread/items/list` (store-dependent) |
| native_event_replay | Unknown durable notification cursor/replay guarantee |
| child_visibility | Partial `collabAgentToolCall`, receiver IDs, last-known agentsStates |
| model_switch | `TurnStartParams.model` for this/subsequent turns; no mid-turn override |
| native_fork | `thread/fork`; persisted native behavior untested |
| usage_metrics | `thread/tokenUsage/updated`; provider availability untested |

## OpenCode 2.0.32

Source: [pinned v2 OpenAPI](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/protocol/openapi.json),
[session types](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/protocol/src/groups/session.ts),
[terminal schema](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/schema/src/session-message.ts).

| Matrix key | Documented surface / explicit limit |
|---|---|
| start | `POST /api/session`, existing-session `/prompt` |
| structured_stream | `/api/event`; explicitly volatile |
| native_session_id | `Session.Info.id` / `Session.ID` |
| native_resume | `/prompt` schedules native loop unless `resume=false`; crash recovery untested |
| terminal_turn_evidence | `Session.Message.Idle` succeeded/failed/interrupted and execution events; ephemeral idle alone insufficient |
| approval | Session permission list/get/reply |
| user_question | Session form list/get/reply/cancel |
| cancel | Session `/interrupt`; only execution owned by that OpenCode process |
| steer | Prompt delivery steer/queue; lacks expected active-turn ID, so Markhor semantics unproven |
| native_history_query | Paginated session `/message`, message detail/context |
| native_event_replay | Separate experimental session `/log?after=...&follow=true`; exclusive aggregate sequence; generic `/api/event` misses disconnected events |
| child_visibility | Partial parentID/list filter; no proven complete descendant tree |
| model_switch | Session `/model` for subsequent provider turns |
| native_fork | Session `/fork` with boundary/provenance |
| usage_metrics | Session/assistant cost and token fields; provider-dependent, untested |

No complete subagent introspection, stale-target steer safety, process containment,
acknowledgement-gap reconciliation or native context restoration is established
from these source inventories. Those remain live/fake/OS validation obligations.
