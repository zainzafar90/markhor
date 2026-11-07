import assert from "node:assert/strict";
import { test } from "node:test";

import { createLru, createWarnOnce, highlightKey, linesFor } from "./highlight-cache.ts";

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

test("the key changes with the path, the size and the text", () => {
  const base = highlightKey("a.ts", "typescript", "let x");

  assert.notEqual(base, highlightKey("b.ts", "typescript", "let x"));
  assert.notEqual(base, highlightKey("a.ts", "typescript", "let y"));
  assert.notEqual(base, highlightKey("a.ts", "typescript", "let x "));
  assert.equal(base, highlightKey("a.ts", "typescript", "let x"));
});

test("a result held for file A is not shown for file B", () => {
  const lines = [[{ tone: null, text: "a" }]];

  assert.equal(linesFor("B", undefined, { key: "A", lines }), null);
  assert.equal(linesFor("A", undefined, { key: "A", lines }), lines);
});

test("a worker failure warns once", () => {
  const seen: string[] = [];
  const warn = createWarnOnce((message) => seen.push(message));

  warn(new Error("csp"));
  warn(new Error("csp"));
  assert.equal(seen.length, 1);
});
