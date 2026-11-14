import assert from "node:assert/strict";
import { test } from "node:test";

import {
  cacheNoticeFor,
  NOTICE_MIN_TOKENS,
  type CacheNoticeFacts,
} from "./cache-notice-decision.ts";
import { cacheNoticeText, idleLabel } from "./cache-notice-text.ts";

const LAST = "2026-11-15T01:00:00Z";
const HOUR = 3_600_000;

function facts(change: Partial<CacheNoticeFacts> = {}): CacheNoticeFacts {
  return {
    harness: "claude",
    lastModelAt: LAST,
    contextTokens: 120_000,
    now: Date.parse(LAST) + 2 * HOUR,
    dismissedFor: null,
    ...change,
  };
}

test("an idle chat with a big context gets the notice", () => {
  assert.deepEqual(cacheNoticeFor(facts()), { idleMs: 2 * HOUR, tokens: 120_000 });
});

test("a chat idle for less than the cache lifetime gets none", () => {
  assert.equal(cacheNoticeFor(facts({ now: Date.parse(LAST) + 4 * 60_000 })), null);
});

test("a small context gets none, and the floor itself counts", () => {
  assert.equal(cacheNoticeFor(facts({ contextTokens: NOTICE_MIN_TOKENS - 1 })), null);
  assert.notEqual(cacheNoticeFor(facts({ contextTokens: NOTICE_MIN_TOKENS })), null);
});

test("an unknown context or a chat that never ran gets none", () => {
  assert.equal(cacheNoticeFor(facts({ contextTokens: undefined })), null);
  assert.equal(cacheNoticeFor(facts({ lastModelAt: undefined })), null);
});

test("a dismissed notice stays away until the next model activity", () => {
  assert.equal(cacheNoticeFor(facts({ dismissedFor: LAST })), null);
  assert.notEqual(cacheNoticeFor(facts({ dismissedFor: "2026-11-14T00:00:00Z" })), null);
});

test("an agent without a known cache lifetime gets none", () => {
  for (const harness of ["codex", "opencode", "pi", "cursor", "acp", "fake"] as const) {
    assert.equal(cacheNoticeFor(facts({ harness })), null, harness);
  }
});

test("an unreadable time gets none", () => {
  assert.equal(cacheNoticeFor(facts({ lastModelAt: "yesterday" })), null);
});

test("the line names the idle time and the context size, never a price", () => {
  const text = cacheNoticeText({ idleMs: 2 * HOUR, tokens: 120_000 });

  assert.equal(
    text,
    "This chat has been idle for 2 h. The next message may re-read about 120K tokens of context.",
  );
  assert.doesNotMatch(text, /\$|cost|price|pay/i);
});

test("idle times read in minutes, hours and days", () => {
  assert.equal(idleLabel(5 * 60_000), "5 min");
  assert.equal(idleLabel(90 * 60_000), "1 h");
  assert.equal(idleLabel(50 * HOUR), "2 days");
});
