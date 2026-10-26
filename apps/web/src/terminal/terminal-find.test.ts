import assert from "node:assert/strict";
import { test } from "node:test";

import { findMatches, MAX_MATCHES, stepMatch } from "./terminal-find.ts";

test("matches carry their row and column and ignore case", () => {
  const found = findMatches(["Hello world", "no", "say hello"], "HELLO");

  assert.deepEqual(found, [
    { row: 0, col: 0, length: 5 },
    { row: 2, col: 4, length: 5 },
  ]);
});

test("one line can hold several matches", () => {
  assert.equal(findMatches(["aaa"], "a").length, 3);
});

test("an empty query finds nothing instead of everything", () => {
  assert.deepEqual(findMatches(["abc"], ""), []);
});

test("matches stop at the cap so a huge buffer cannot freeze the page", () => {
  const lines = Array.from({ length: MAX_MATCHES + 50 }, () => "x");

  assert.equal(findMatches(lines, "x").length, MAX_MATCHES);
});

test("stepping wraps around both ends", () => {
  assert.equal(stepMatch(3, 2, 1), 0);
  assert.equal(stepMatch(3, 0, -1), 2);
  assert.equal(stepMatch(3, null, 1), 0);
  assert.equal(stepMatch(0, null, 1), null);
});
