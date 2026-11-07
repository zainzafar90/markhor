import assert from "node:assert/strict";
import { test } from "node:test";

import {
  BYTES_PER_SOURCE_CHAR,
  HIGHLIGHT_CACHE_BYTES,
  cachedLines,
  createLru,
  createWarnOnce,
  highlightCache,
  highlightKey,
  linesFor,
} from "./highlight-cache.ts";
import { highlightLines } from "../markdown/code/markdown-highlight.ts";

test("the LRU drops the oldest entry past its limit", () => {
  const lru = createLru<number>(50);

  for (let at = 0; at < 51; at += 1) {
    lru.set(`k${at}`, at);
  }

  assert.equal(lru.size(), 50);
  assert.equal(lru.get("k0"), undefined);
  assert.equal(lru.get("k50"), 50);
});

test("reading an entry keeps it from being the oldest", () => {
  const lru = createLru<number>(2);

  lru.set("a", 1);
  lru.set("b", 2);
  lru.get("a");
  lru.set("c", 3);
  assert.equal(lru.get("b"), undefined);
  assert.equal(lru.get("a"), 1);
});

test("the byte budget evicts oldest entries before the count does", () => {
  const lru = createLru<number>(50, { max: 10, weigh: (value) => value });

  lru.set("a", 4);
  lru.set("b", 4);
  lru.set("c", 4);
  assert.equal(lru.get("a"), undefined);
  assert.equal(lru.get("b"), 4);
  assert.equal(lru.size(), 2);
});

test("one entry over the whole budget is not kept", () => {
  const lru = createLru<number>(50, { max: 10, weigh: (value) => value });

  lru.set("big", 11);
  assert.equal(lru.size(), 0);
});

test("the shared cache stays under its byte budget with large files", () => {
  const text = "const value = 1;\n".repeat(5_000);

  for (let at = 0; at < 60; at += 1) {
    highlightCache.set(`k${at}`, { text: `${text}${at}`, lines: [] });
  }

  assert.ok(highlightCache.size() * text.length * BYTES_PER_SOURCE_CHAR <= HIGHLIGHT_CACHE_BYTES);
  assert.ok(highlightCache.size() < 50);
});

test("the key changes with the path, the size and the text", () => {
  const base = highlightKey("a.ts", "typescript", "let x");

  assert.notEqual(base, highlightKey("b.ts", "typescript", "let x"));
  assert.notEqual(base, highlightKey("a.ts", "typescript", "let y"));
  assert.notEqual(base, highlightKey("a.ts", "typescript", "let x "));
  assert.equal(base, highlightKey("a.ts", "typescript", "let x"));
});

test("colliding keys with different text miss instead of showing the old text", () => {
  const first = "const x = 0x655b3acc;";
  const second = "const x = 0x49abab2c;";
  const key = highlightKey("a.ts", "typescript", first);

  assert.equal(key, highlightKey("a.ts", "typescript", second));
  highlightCache.set(key, { text: first, lines: highlightLines(first, "typescript") });
  assert.ok(cachedLines(key, first) !== undefined);
  assert.equal(cachedLines(key, second), undefined);
});

test("a result held for file A is not shown for file B or for other text", () => {
  const lines = [[{ tone: null, text: "a" }]];
  const held = { key: "A", text: "a", lines };

  assert.equal(linesFor("B", "a", held), null);
  assert.equal(linesFor("A", "b", held), null);
  assert.equal(linesFor("A", "a", held), lines);
});

test("a worker failure warns once", () => {
  const seen: string[] = [];
  const warn = createWarnOnce((message) => seen.push(message));

  warn(new Error("csp"));
  warn(new Error("csp"));
  assert.equal(seen.length, 1);
});
