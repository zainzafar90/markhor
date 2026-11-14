import assert from "node:assert/strict";
import { test } from "node:test";

import { createThumbnailCache, createThumbnailLoader } from "./thumbnail-cache.ts";

function fakeUrls() {
  const revoked: string[] = [];
  let next = 0;

  return {
    revoked,
    urls: {
      createObjectURL: () => {
        next += 1;
        return `blob:${next}`;
      },
      revokeObjectURL: (url: string) => {
        revoked.push(url);
      },
    },
  };
}

const blob = (size: number): Blob => new Blob([new Uint8Array(size)]);

test("thumbnails stay within the byte budget, oldest out first, urls revoked", () => {
  const { urls, revoked } = fakeUrls();
  const cache = createThumbnailCache(100, urls);

  cache.put("a", blob(40));
  cache.put("b", blob(40));
  cache.get("a");
  cache.put("c", blob(40));

  assert.equal(cache.usedBytes(), 80);
  assert.equal(cache.get("b"), null);
  assert.deepEqual(revoked, ["blob:2"]);
  assert.equal(cache.get("a"), "blob:1");
});

test("a single thumbnail larger than the budget is still shown", () => {
  const { urls } = fakeUrls();
  const cache = createThumbnailCache(10, urls);

  assert.equal(cache.put("big", blob(50)), "blob:1");
  assert.equal(cache.get("big"), "blob:1");
});

test("one fetch serves every row that asks for the same image", async () => {
  const loader = createThumbnailLoader();
  let fetched = 0;
  const fetchBytes = async () => {
    fetched += 1;

    return { kind: "ok" as const, status: 200, value: blob(8) };
  };
  const [first, second] = await Promise.all([
    loader.load("a", fetchBytes),
    loader.load("a", fetchBytes),
  ]);

  assert.equal(first.kind, "ready");
  assert.deepEqual(second, first);
  assert.equal(fetched, 1);
  assert.notEqual(loader.cached("a"), null);
});
