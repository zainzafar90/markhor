# Markhor wave 1 contract

Status: **draft.** Zain asked for an overnight build before reviewing it, so every *call* below is open to change.
Code rules: [ENGINEERING.md](../../../ENGINEERING.md). The old plan's PROTOCOL.md and RECOVERY.md are background; this file wins.

## Why

Zain wants a chat UI for native coding agents that feels instant at any thread length and
never loses, duplicates or stalls a message across Mac and phone, even on a bad network.
Wave 1 builds three pieces in parallel. This file and the runtime design are the only things they share, so the pieces fit together.

## Wave 1 goal

One real Claude Code conversation, opened in two browsers (desktop and phone layout), with
sends that survive a bad network: no lost sends, no duplicates, no silent resends.

**Non-goals for wave 1:** Codex, OpenCode, projects/worktrees, search, desktop shell, steer,
approvals UI, multiple owners or hosts.
**Anti-goals (a failure even if it "works"):** a send that runs twice; a crash shown as done;
an auto-resend after an unclear outcome; a stuck "working" state with no way out.

## Pieces and owners

| Piece | Path | Owner session | Builds against |
|---|---|---|---|
| Contract | `crates/contract` | this session (integrator) | — |
| Server core | `crates/server` (binary `markhor`) | session S1 | contract + fake adapter |
| Claude adapter | `crates/adapter-claude` | session S2 | contract only |
| Web UI | `apps/web` | session S3 | contract fixtures + mock client |

Only the integrator changes `crates/contract`. A piece that needs a change asks; it never edits it.
Rust workspace at the repo root. pnpm for `apps/web`.

`crates/contract` holds the Rust types plus **golden JSON fixtures** in `crates/contract/fixtures/`
(one file per command, reply and event shape). Rust tests and web tests both parse every fixture,
so drift fails a test on either side. TypeScript types are written by hand next to the web code that uses them.
*Integrator's call:* fixtures instead of a code generator, so no new dependency.

## IDs

| ID | Made by | Format | Notes |
|---|---|---|---|
| `environment_id` | server, first start | UUIDv7 | One per SQLite database |
| `journal_generation` | server | integer | Bumped on restore; old cursors become invalid |
| `conversation_id` | **client**, on create | UUIDv7 | Same ID for every retry of that create |
| `command_id` | **client**, on first send | UUIDv7 | Same ID for every retry of that send |
| `run_id` | server, at dispatch | UUIDv7 | One per native turn |
| `native_session_id` | server, before the first run | UUID | Passed to Claude; stdout must echo it |
| `seq` | server | u64, per environment, gapless | Event cursor |
| `revision` | server | u64, per conversation | |

## Writes

| Endpoint | Body | Notes |
|---|---|---|
| `POST /v1/conversations` | `conversation_id, title?, cwd?, subagents?` | Idempotent by ID; a different body → 409 `conversation_id_conflict`; `subagents` defaults to `off` for Codex, `on` otherwise |
| `POST /v1/conversations/{id}/settings` | `subagents?: on \| off, default_model?, expected_settings_revision?` | Same value replays; a change journals `conversation.settings_changed`, answers `settings_revision` (that event's seq) and `uncached_reread: true` once the chat has a session; a change whose `expected_settings_revision` is not the current one → 409 `settings_conflict`. Chat summaries carry `settings_revision` (0: never changed) |
| `POST /v1/conversations/{id}/commands` | below | Send or interrupt |
| `POST /v1/conversations/{id}/queue/resume` | `{}` | Resumes a paused queue; no-op if active |
| `POST /v1/commands/{command_id}/resolve` | `action: cancel \| mark_done` | `cancel` for `queued` or `dispatch_unknown`; `mark_done` for `dispatch_unknown` only |
| `POST /v1/commands/{command_id}/send-again` | empty body | reply `{ command_id, environment_id }`: the new command, id derived from the original (`markhor-send-again` after dispatch_unknown, `markhor-retry-failed` after a failed or interrupted run); one transaction cancels an unknown original, carries its files and submits; repeats return the same id; any other status is 400 |
| `POST /v1/conversations/{id}/commands/{command_id}/abandon` | empty body | reply `{ outcome: abandoned }` (that id is refused for good, 409 `command_id_conflict`) or `{ outcome: exists, status }` (a receipt exists; nothing changes) |

New conversations only; wave 1 never imports an existing Claude session. `cwd` must be an existing
absolute directory; without it the server makes `<data_dir>/scratch/{conversation_id}`.
*Send again* is client-side: a new `command_id` with the same text.

### Commands

```json
{ "command_id": "…", "kind": "queue_next", "text": "…",
  "settings": { "model": null }, "expected_environment_id": "…" }
```

- `kind`: wave 1 accepts `queue_next` and `interrupt` (`interrupt` adds `expected_run_id`). `steer` returns 422 `unsupported`.
- `settings.model`: `null` means "use the conversation default".
- Fingerprint = SHA-256 of the canonical JSON `["markhor.cmd.v1", conversation_id, kind, text, model, expected_run_id]`. Text bytes as sent.

Replies (always JSON, always include `environment_id`):

| Status | Meaning | Client does |
|---|---|---|
| 201 | Accepted. Body: receipt + current status | Show `queued` |
| 200 `replayed: true` | Same ID and fingerprint seen before | Same as 201 |
| 409 `command_id_conflict` | Same ID, different fingerprint | Show an error; never reuse the ID |
| 409 `environment_mismatch` | Different backend | Stop, ask the user |
| 409 `run_mismatch` | Interrupt for a run that isn't active | Refresh the conversation |
| 422 `unsupported` / 400 `invalid` | Rejected, nothing stored | Show an error |
| 401 `unauthorized` | Nothing stored | Stop; ask for the token again |
| 404 `not_found` | Unknown conversation, nothing stored | Stop; reload conversations |
| 429 `rate_limited` | Nothing stored | Retry the **same** ID after `Retry-After` |
| 503 `persistence_failed`, timeout, network error | **Unknown** | Retry with the **same** ID; never a new one |

Receipt (immutable once written): `command_id, conversation_id, kind, fingerprint, queue_position,
seq, revision, accepted_at, settings_snapshot`.

The server acknowledges only after COMMIT, with SQLite `journal_mode=WAL` and `synchronous=FULL`.

## States

**Send (client only):** `draft → sending → accepted`. Any unknown reply goes to `unconfirmed` and auto-retries
with the same ID using backoff (1 s, 2 s, 4 s … capped at 30 s). Each unaccepted send is saved in
`localStorage` as `{command_id, conversation_id, kind, text, model}` before the first POST, so a reload
resumes retrying it. A stored record that doesn't parse is shown as broken, never sent. It's deleted once accepted.

**Command (server):**

```text
queued → dispatching → running → completed | failed | interrupted
                    ↘ dispatch_unknown          queued → cancelled
```

`dispatch_unknown`: the adapter may have started the turn, but the server didn't record proof. The command
is **never** re-sent automatically. The user picks *Mark done*, *Send again as a new message* or *Cancel*.
Resolving it (either action) resumes the queue.

**Queue (per conversation):** `active | paused { reason }`. It drains only after `completed`. Any other end
pauses it. The user resumes it explicitly. The server drains it, not the browser. Different
conversations run at the same time; one conversation has at most one run.

**Connection (client only):** `connected | reconnecting | offline`. Shown separately from run state.

## Events

Every event has the same envelope:

```json
{ "environment_id": "…", "journal_generation": 1, "seq": 42, "conversation_id": "…",
  "run_id": null, "command_id": null, "at": "RFC 3339 UTC", "type": "…", "data": {} }
```

| `type` | `data` |
|---|---|
| `conversation.created` | `title, default_model, cwd` |
| `command.accepted` | receipt + `text` (so other devices can show it) |
| `command.resolved` | `action: cancel \| mark_done` |
| `queue.paused` / `queue.resumed` | `reason` |
| `run.started` | `native_session_id, model` |
| `run.text` | `block_id, text` (appended chunk) |
| `run.reasoning` | `block_id, text` |
| `run.tool_call` | `tool_id, name, input_preview, input_blob_id?` (preview ≤ 4 KiB; full input as a blob) |
| `run.tool_result` | `tool_id, is_error, output_preview, blob_id?` |
| `conversation.settings_changed` | `subagents` |
| `run.usage` | `scope: self_only \| tree, completeness: complete \| children_unknown, run?, session?, models[]`; `run` is this run alone (sum it), `session` the agent's running total (never sum it), each a token-count object `uncached_input_tokens, cache_read_tokens?, cache_write_tokens?, cache_write_5m_tokens?, cache_write_1h_tokens?, output_tokens, reported_cost_usd?` (null = not reported; output includes reasoning). The server fills a missing `run` from the last stored `session` of the same agent session. |
| `run.ended` | `status: completed \| failed \| interrupted, error?` |
| `run.dispatch_unknown` | `reason` |

Text and reasoning deltas are merged into one event every 50 ms or 2 KiB, whichever comes first.
*Integrator's call:* every event is journaled, nothing is ephemeral, so replay is complete.

## Reading and sync

```text
GET /v1/environment                         → { environment_id, journal_generation, seq }
GET /v1/conversations                       → summaries (title, status, last activity)
GET /v1/conversations/{id}/blocks?before=&limit=100   → newest-first page, ≤ 256 KiB
GET /v1/blobs/{blob_id}                     → large tool output, on demand
GET /v1/events?after={seq}                  → SSE stream; id = seq; honours Last-Event-ID
```

A page is `{ environment_id, journal_generation, seq, blocks, next_before }`. A block is
`{ block_id, ordinal, command_id?, run_id?, kind, … }`, where `kind` is one of:
- `user_text { text, status }`
- `assistant_text { text }` / `reasoning { text }`
- `tool { tool_id, name, input_preview, input_blob_id?, is_error?, output_preview?, blob_id? }`
- `run_status { status, error? }`

`ordinal` is the block's position in the conversation. `before` and `next_before` are ordinals.
Events carry `block_id`, so the client folds `run.*` events into blocks exactly as the server does.

**Paging has two shapes, on purpose.** Blocks page by `before`: an ordinal in a gapless sequence that also orders the
journal, so the cursor is a number the client can read. Lists with no such sequence, such as projects, page by an opaque
`cursor` the server hands back as `next_cursor`; a client passes it on unread. A new list uses `cursor`. `before` stays
only for blocks.

- On connect: read the page and `seq` together, then stream events after that `seq`. Apply events idempotently by `seq`.
- A cursor that is too old, or a `journal_generation` mismatch, gets a `resync_required` SSE event. The client reloads the page.
- SSE only carries events. It never starts, resumes or re-sends anything.

## Runtime

Adapter boundary, dispatch order, access and the wave 1 gates are in the
[runtime design](2026-10-24-markhor-runtime-design.md).
