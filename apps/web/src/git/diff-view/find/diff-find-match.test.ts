import assert from "node:assert/strict";
import { test } from "node:test";

import {
  findAttrs,
  findSpans,
  keptIndex,
  matchKey,
  MAX_SPANS_PER_LINE,
  positionLabel,
  stepIndex,
} from "./diff-find-match.ts";

test("spans are literal, case-insensitive and non-overlapping", () => {
  assert.deepEqual(findSpans("Foo foo FOO", "foo"), [
    { start: 0, end: 3 },
    { start: 4, end: 7 },
    { start: 8, end: 11 },
  ]);
  assert.equal(findSpans("aaaa", "aa").length, 2);
});

test("regex characters match as text", () => {
  assert.deepEqual(findSpans("a.b a*b", ".*"), []);
  assert.deepEqual(findSpans("a(b)", "(b)"), [{ start: 1, end: 4 }]);
});

test("an empty query matches nothing and a line is capped", () => {
  assert.deepEqual(findSpans("abc", ""), []);
  assert.equal(findSpans("a".repeat(1000), "a").length, MAX_SPANS_PER_LINE);
});

test("stepping wraps both ways", () => {
  assert.equal(stepIndex(-1, 3, 1), 0);
  assert.equal(stepIndex(-1, 3, -1), 2);
  assert.equal(stepIndex(2, 3, 1), 0);
  assert.equal(stepIndex(0, 3, -1), 2);
  assert.equal(stepIndex(0, 0, 1), -1);
});

test("the label reads count, none, or nothing", () => {
  assert.equal(positionLabel(1, 4, "x"), "2 of 4");
  assert.equal(positionLabel(-1, 0, "x"), "No matches");
  assert.equal(positionLabel(-1, 0, ""), "");
});

const same = (left: string, right: string): boolean => left === right;

test("a grown list keeps the selected match, else starts at the first", () => {
  assert.equal(keptIndex("c", ["a", "b", "c", "d"], same), 2);
  assert.equal(keptIndex("c", ["x", "a", "b", "c"], same), 3);
  assert.equal(keptIndex("gone", ["a", "b"], same), 0);
  assert.equal(keptIndex(undefined, ["a"], same), 0);
  assert.equal(keptIndex("a", [], same), -1);
});

const key = (offset: number) => matchKey("diff-a.ts", "new", "7", offset);

test("a match key ignores nodes and keeps the selection across a rebuild", () => {
  const before = [{ key: key(0) }, { key: key(5) }];
  const rebuilt = [{ key: key(0) }, { key: key(5) }, { key: key(9) }];

  assert.equal(
    keptIndex(before[1], rebuilt, (a, b) => a.key === b.key),
    1,
  );
  assert.notEqual(matchKey("a", "old", "7", 0), matchKey("a", "new", "7", 0));
});

test("find attributes use the side's own line number", () => {
  const line = { oldNo: 3, newNo: null };

  assert.equal(findAttrs(line, 0, "old")["data-find-line"], "3");
  assert.equal(findAttrs(line, 4, "new")["data-find-line"], "i4");
});
