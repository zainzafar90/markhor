import assert from "node:assert/strict";
import { test } from "node:test";

import { CACHE_BUDGET_BYTES, contentHash, createMarkdownCache } from "./markdown-cache.ts";
import type { MdDocument } from "./markdown-tree.ts";

function doc(text: string): MdDocument {
  return { blocks: [{ kind: "paragraph", children: [{ kind: "text", text }] }], omitted: 0 };
}

test("the budget is about 16 MiB", () => {
  assert.equal(CACHE_BUDGET_BYTES, 16 * 1024 * 1024);
});

test("a hit is keyed by content, not by block", () => {
  const cache = createMarkdownCache(1_000);
  const parsed = doc("same");

  cache.put("same text", parsed, 10, "txt:same text");

  assert.equal(cache.get("same text"), parsed);
  assert.equal(cache.get("other text"), undefined);
  assert.equal(contentHash("same text"), contentHash("same text"));
  assert.notEqual(contentHash("same text"), contentHash("same texu"));
});

test("evicts least recently used entries past the byte budget", () => {
  const cache = createMarkdownCache(300);

  cache.put("a", doc("a"), 100, "txt:a");
  cache.put("b", doc("b"), 100, "txt:b");
  cache.put("c", doc("c"), 100, "txt:c");
  cache.get("a");
  cache.put("d", doc("d"), 100, "txt:d");

  assert.equal(cache.get("b"), undefined, "b was least recently used");
  assert.ok(cache.get("a") && cache.get("c") && cache.get("d"));
  assert.equal(cache.usedBytes(), 300);
  assert.equal(cache.size(), 3);
});

test("an entry larger than the budget is not kept", () => {
  const cache = createMarkdownCache(100);

  cache.put("small", doc("small"), 50, "txt:small");
  cache.put("huge", doc("huge"), 101, "txt:huge");

  assert.equal(cache.get("huge"), undefined);
  assert.ok(cache.get("small"));
  assert.equal(cache.usedBytes(), 50);
});

test("replacing and deleting keep the byte count right", () => {
  const cache = createMarkdownCache(1_000);

  cache.put("x", doc("x"), 100, "txt:x");
  cache.put("x", doc("x2"), 40, "txt:x");
  assert.equal(cache.usedBytes(), 40);

  cache.delete("x");
  assert.equal(cache.usedBytes(), 0);
  assert.equal(cache.get("x"), undefined);
});

test("an owner's newer prefix replaces its older one, not other owners'", () => {
  const cache = createMarkdownCache(1_000);

  cache.put("ab", doc("ab"), 10, "txt:1");
  cache.put("a", doc("a"), 10, "txt:2");
  cache.put("abc", doc("abc"), 10, "txt:1");
  cache.put("x", doc("x"), 10, "txt:1");

  assert.equal(cache.get("ab"), undefined, "superseded by abc");
  assert.ok(cache.get("a") && cache.get("abc") && cache.get("x"));
  assert.equal(cache.usedBytes(), 30);
});
