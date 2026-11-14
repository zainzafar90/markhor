# Notice when a Claude chat resumes after its prompt cache expired

Investigation only. Nothing is built, because the server part is more than a small field. Row 2 of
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
