import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import {
  CLAUDE_CACHE_LIFETIME_MS,
  type IdleCompactionMode,
} from "../contract/cache/idle-compaction-contract.ts";
import { compactionText } from "../context/context-meter-model.ts";
import { cacheLifetimeMs } from "./cache-lifetime.ts";
import { cacheNoticeText } from "./cache-notice-text.ts";
import { compactsBeforeSending, idleCompactionText } from "./idle-compaction-decision.ts";

type Vectors = {
  cache_lifetime_ms: number;
  dividers: { before: number | null; after: number | null; idle: boolean; text: string }[];
  notices: { mode: IdleCompactionMode | null; idle_ms: number; tokens: number; text: string }[];
};

/* shared with the phone core's tests */
const vectors: Vectors = JSON.parse(
  readFileSync(
    new URL("../../../../crates/contract/fixtures/vectors/compaction-text.json", import.meta.url),
    "utf8",
  ),
);

test("the cache lifetime is the shared one", () => {
  assert.equal(CLAUDE_CACHE_LIFETIME_MS, vectors.cache_lifetime_ms);
  assert.equal(cacheLifetimeMs("claude"), vectors.cache_lifetime_ms);
  assert.equal(cacheLifetimeMs("codex"), null);
});

test("dividers read as the shared vectors", () => {
  for (const row of vectors.dividers) {
    const counts = { before_tokens: row.before, after_tokens: row.after };

    assert.equal(compactionText(counts, row.idle ? "idle" : undefined), row.text);
  }
});

test("the idle line reads as the shared vectors", () => {
  for (const row of vectors.notices) {
    const notice = { idleMs: row.idle_ms, tokens: row.tokens };
    const mode = row.mode ?? undefined;
    const text = compactsBeforeSending(mode, "claude", notice)
      ? idleCompactionText(notice)
      : cacheNoticeText(notice, mode);

    assert.equal(text, row.text);
  }
});
