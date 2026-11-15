# Notice when a Claude chat resumes after its prompt cache expired

Built on 15 November 2026 in a smaller form than the shape below (see "What was built" at the end). Row 2 of
`docs/research/2026-11-14-t3-quirks-gap.md`.

## The question

A Claude chat idle past the prompt-cache lifetime re-reads its whole context at full price on the next send. Can the
server expose "cache likely expired" so clients warn before sending?

## What T3 assumes

`packages/client-runtime/src/state/contextWindow.ts:22` falls back to 70 minutes: Claude's 1-hour cache plus slack.
`shouldOfferResumeCompaction` (`:213`) offers a compaction when the provider is Claude, the context is above a token
floor (`COMPACTION_SUGGESTION_MIN_TOKENS`), and `now - updatedAt` of the last token usage is at least the TTL. The
TTL can be overridden per provider setting (`promptCacheTtlMs`). The 1-hour figure holds for subscription logins;
API-key use gets the 5-minute cache, so one fixed number is wrong for some users.

## What Markhor has

- `ConversationSummary.last_activity_at` (`crates/contract/src/block-summary.rs`) is bumped by every journaled event
  (`journal-append.rs:59`), including ones that make no model call, so it is not "last model call".
- The model call time and fill exist only as `run.context` journal rows. `usage/chat-context.rs` reads the last
  20 runs' readings for a chat; the fill has no time attached and is not on the summary.
- The cache lifetime is visible per call: `claude-usage.rs:104-111` splits cache writes into `ephemeral_5m` and
  `ephemeral_1h` tokens. Nothing stores which one the chat's last call used.

## Why it is not a small field

A correct flag needs three things that are each missing: the time of the last model call (not `last_activity_at`),
the context size (to skip tiny chats), and the account's cache lifetime (5 min or 1 h, from the usage split of the
last call). That is a new per-chat read over the journal on every summary build, or a stored column (migration,
undo test, summary and web/iOS fixtures), and a settings choice for the TTL. A wrong guess either nags on every
return to a chat (5 min) or never warns API-key users.

## Proposed shape, when it is built

1. Store, when a Claude run ends, `last_model_call_at`, `context_tokens` and `cache_ttl_secs` (60 s x 5 or x 60,
   from the usage split; absent when the call reported none) in one small per-chat row.
2. Add one optional field on the summary, `cache_expires_at`, set only above the token floor. Clients compare it
   with their clock and show "Compact first / Send as is" once, reusing `/compact`. No timer and no tokens spent
   unless the user taps.
3. Fixtures for the summary in `crates/contract` and `apps/web`, and the iOS decoder test.

Not started: it touches the contract, the store and both clients. Raise it as its own spec.

## What was built (15 November 2026)

**Server.** Migration 76 adds two nullable columns to `conversations`: `last_model_at` and `context_tokens`. They are
written where the run's context reading is journaled (`record_context`), which for Claude is the end of the run (its
`result` frame), and by a compaction (its size after, or unknown). Rebuild from the journal restores them. The chat
summary gets two optional fields, `last_model_at` (RFC 3339) and `context_tokens`; absent means the chat never ran or
the size is unknown. The size is the same fill that feeds the header's context percent. No cache lifetime is stored,
and no flag: the lifetime is the agent's fact and lives in the web client.

**Lifetime.** `apps/web/src/cache-notice/cache-lifetime.ts`: Claude 5 minutes. Claude's cache is 5 minutes with an API
key and 1 hour on a subscription (T3 assumes 70 minutes: `packages/client-runtime/src/state/contextWindow.ts:22`,
Claude's 1 h plus slack), and it depends on plan and flags, so the shorter one is used, as asked. Cost of that choice:
the line shows on most returns after 5 minutes to a big chat, also for subscribers whose cache still lives. Switch the
value to 60 minutes to warn only when sure. Codex, OpenCode and the rest: lifetime unknown, no notice.

**Threshold.** 50,000 tokens (T3 uses 200,000). Claude Code's own prompt and tools are about 20k, so under 50k little
chat is left to re-read.

**Web.** Once the composer has been focused or has text, and the chat's last model activity is older than the
lifetime, and the context is at least the threshold, one quiet line shows above the composer: "This chat has been
idle for 2 h. The next message may re-read about 120K tokens of context." with "Compact first" (the existing
`/compact` send, queued like a message) and "Dismiss". Dismissal is kept per chat until the next model activity
changes `last_model_at`. The line does not move the text field. It claims a read of tokens, never a price. It never
shows for a chat that never ran or whose size is unknown. The decision is a pure function with tests
(`cache-notice-decision.ts`). Time uses the shared 60-second clock, so no new timer. Fixture:
`conversation-list-cache.json`. Phone: not done (debt). Agent switches keep the old chat's reading until the next run.

**Phone (15 November 2026).** `cache_notice` in `crates/mobile-core/src/chat/chat-idle-notice.rs` returns the line and
whether it compacts first, from the web's rule (`compactsBeforeSending`) and words, with the web's test vectors
ported. The mode comes from `/v1/settings/idle-compaction` (iPhone settings, "Compact idle chats"; read per server
when a chat opens). With the mode on, a big idle Claude chat reads "Idle 2 h · will compact about 250K tokens before
sending" with one button, "Send without compacting", which sets `skip_idle_compaction` on that chat's next message only
(a `/compact` send leaves it). Below the 200,000-token floor, or with the mode off or not loaded, the old line and
"Compact first" stay.
