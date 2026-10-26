import assert from "node:assert/strict";
import { test } from "node:test";

import { createImageCache } from "./rich-image-cache.ts";

const blob = (size: number): { size: number } => ({ size });

test("a read image comes back until it expires, so scrolling back does not refetch", () => {
  let now = 1_000;
  const cache = createImageCache({ maxBytes: 100, ttlMs: 60_000, now: () => now });
  const image = blob(10);

  cache.put("chat:a.png", image);
  assert.equal(cache.get("chat:a.png"), image);
  now += 59_999;
  assert.equal(cache.get("chat:a.png"), image);
  now += 1;
  assert.equal(cache.get("chat:a.png"), undefined);
});

test("an agent that rewrites the file gets a fresh read after the ttl, not a stale screenshot", () => {
  let now = 0;
  const cache = createImageCache({ maxBytes: 100, ttlMs: 1_000, now: () => now });

  cache.put("k", blob(1));
  now = 1_000;

  assert.equal(cache.get("k"), undefined);
});

test("the oldest images go first when the byte budget is passed", () => {
  const cache = createImageCache({ maxBytes: 25, ttlMs: 60_000, now: () => 0 });

  cache.put("a", blob(10));
  cache.put("b", blob(10));
  cache.put("c", blob(10));

  assert.equal(cache.get("a"), undefined);
  assert.notEqual(cache.get("c"), undefined);
});

test("an image bigger than the whole budget is not kept", () => {
  const cache = createImageCache({ maxBytes: 5, ttlMs: 60_000, now: () => 0 });

  cache.put("big", blob(50));

  assert.equal(cache.get("big"), undefined);
});
