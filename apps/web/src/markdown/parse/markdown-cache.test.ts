import assert from "node:assert/strict";
import { test } from "node:test";

import { CACHE_BUDGET_BYTES, contentHash, createMarkdownCache } from "./markdown-cache.ts";
import type { ParseInput } from "./markdown-protocol.ts";
import type { MdDocument } from "./markdown-tree.ts";

function doc(text: string): MdDocument {
  return {
    blocks: [{ kind: "paragraph", children: [{ kind: "text", text }] }],
    omitted: 0,
    fence: null,
  };
}

function streamed(text: string): ParseInput {
  return { text, streaming: true };
}

test("the budget is about 16 MiB", () => {
  assert.equal(CACHE_BUDGET_BYTES, 16 * 1024 * 1024);
});

test("a hit is keyed by content, not by block", () => {
  const cache = createMarkdownCache(1_000);
  const parsed = doc("same");

  cache.put(streamed("same text"), parsed, 10, "txt:same text");

  assert.equal(cache.get(streamed("same text")), parsed);
  assert.equal(cache.get(streamed("other text")), undefined);
  assert.equal(cache.get({ text: "same text", streaming: false }), undefined, "mended differs");
  assert.equal(contentHash("same text"), contentHash("same text"));
  assert.notEqual(contentHash("same text"), contentHash("same texu"));
});

test("evicts least recently used entries past the byte budget", () => {
  const cache = createMarkdownCache(300);

  cache.put(streamed("a"), doc("a"), 100, "txt:a");
  cache.put(streamed("b"), doc("b"), 100, "txt:b");
  cache.put(streamed("c"), doc("c"), 100, "txt:c");
  cache.get(streamed("a"));
  cache.put(streamed("d"), doc("d"), 100, "txt:d");

  assert.equal(cache.get(streamed("b")), undefined, "b was least recently used");
  assert.ok(cache.get(streamed("a")) && cache.get(streamed("c")) && cache.get(streamed("d")));
  assert.equal(cache.usedBytes(), 300);
  assert.equal(cache.size(), 3);
});

test("an entry larger than the budget is not kept", () => {
  const cache = createMarkdownCache(100);

  cache.put(streamed("small"), doc("small"), 50, "txt:small");
  cache.put(streamed("huge"), doc("huge"), 101, "txt:huge");

  assert.equal(cache.get(streamed("huge")), undefined);
  assert.ok(cache.get(streamed("small")));
  assert.equal(cache.usedBytes(), 50);
});

test("replacing and deleting keep the byte count right", () => {
  const cache = createMarkdownCache(1_000);

  cache.put(streamed("x"), doc("x"), 100, "txt:x");
  cache.put(streamed("x"), doc("x2"), 40, "txt:x");
  assert.equal(cache.usedBytes(), 40);

  cache.delete(streamed("x"));
  assert.equal(cache.usedBytes(), 0);
  assert.equal(cache.get(streamed("x")), undefined);
});

test("an owner's newer prefix replaces its older one, not other owners'", () => {
  const cache = createMarkdownCache(1_000);

  cache.put(streamed("ab"), doc("ab"), 10, "txt:1");
  cache.put(streamed("a"), doc("a"), 10, "txt:2");
  cache.put(streamed("abc"), doc("abc"), 10, "txt:1");
  cache.put(streamed("x"), doc("x"), 10, "txt:1");

  assert.equal(cache.get(streamed("ab")), undefined, "superseded by abc");
  assert.ok(cache.get(streamed("a")) && cache.get(streamed("abc")) && cache.get(streamed("x")));
  assert.equal(cache.usedBytes(), 30);
});
