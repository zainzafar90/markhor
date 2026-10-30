# Markhor contract v2: agent choice, search, single owner

Status: **draft**, an addition to the [wave 1 contract](2026-10-24-markhor-contract-design.md) and
[runtime](2026-10-24-markhor-runtime-design.md). Every *call* here is the integrator's and open to change.

## Why

Zain runs Claude Code, Codex and OpenCode side by side, so each chat picks its agent. Long histories
need server-side search. Two servers on one data folder would break "one owner per session".

## Agent per conversation

- New type `Harness`: `claude | codex | opencode | fake` (JSON snake_case).
- `markhor serve --harness <h>` is repeatable. The first one is the default. Without the flag the list is `[claude]`.
- `POST /v1/conversations` takes an optional `harness`. Absent means the server default.
  A harness the server didn't enable gets 422 `unsupported`, and nothing is stored.
- The harness is part of the create's idempotency: same `conversation_id`, different harness → 409 `conversation_id_conflict`.
- `harness` is added to: `ConversationCreatedReply`, the `conversation.created` event data, and `ConversationSummary`.
- `SettingsSnapshot.harness` becomes `Harness` instead of a free string.
- `GET /v1/environment` adds `harnesses` (the enabled list, default first).
- A conversation's harness never changes. One conversation always talks to one agent's native session.

## Search

`GET /v1/search?q=<text>&conversation_id=<id>&limit=<n>`

- `q` is required: 1–200 characters after trimming, else 400 `invalid`. `conversation_id` is optional.
  `limit` is 1–50, default 20.
- Searches user text, assistant text and tool previews with SQLite FTS5.
  - The user's words are quoted as FTS5 string literals, so FTS5 syntax in `q` is never interpreted.
  - Words are matched as prefixes, and every word must match.
- Reply `SearchResults { environment_id, query, hits }`.
  - Each hit is `SearchHit { conversation_id, block_id, ordinal, kind, snippet }`.
  - `kind` is `user_text | assistant_text | tool`.
  - `snippet` is plain text, at most 200 characters, around the first match. The client highlights the words itself.
  - Hits come newest first.
- Jump to a hit: the client loads `GET /v1/conversations/{id}/blocks?before=<ordinal + 50>` and scrolls to the block.
- Gate: p95 ≤ 300 ms server side on the 50k-message fixture.

## Single owner of a data folder

`markhor serve` takes an exclusive OS lock (`flock`) on `<data_dir>/markhor.lock` before opening the database.
A second server on the same folder exits non-zero, with an error naming the folder. The lock is released by
the OS when the process dies, so `kill -9` never leaves a stale lock.
