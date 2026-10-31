import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import { patchLines } from "../../git/diff-patch.ts";
import { isMarked } from "./pr-review-mark.ts";

const lines = patchLines(
  ["@@ -10,3 +10,4 @@", " keep", "-old", "+new", "+extra", " tail"].join("\n"),
);

function pending(over: Partial<PrLineComment>): PrLineComment {
  return { path: "a.ts", line: 11, start_line: null, side: "right", body: "x", ...over };
}

test("a right side comment marks the added line with that new number", () => {
  assert.equal(isMarked([pending({})], "a.ts", lines[3]), true);
});

test("a right side comment does not mark the deleted line that shares its number", () => {
  assert.equal(isMarked([pending({})], "a.ts", lines[2]), false);
});

test("a left side comment marks the deleted line by its old number", () => {
  assert.equal(isMarked([pending({ side: "left" })], "a.ts", lines[2]), true);
});

test("a range comment marks every line in the range", () => {
  const range = pending({ line: 12, start_line: 10 });

  assert.deepEqual(
    [1, 3, 4].map((at) => isMarked([range], "a.ts", lines[at])),
    [true, true, true],
  );
});

test("a comment on another file marks nothing here", () => {
  assert.equal(isMarked([pending({})], "b.ts", lines[3]), false);
});

test("a missing line is never marked", () => {
  assert.equal(isMarked([pending({})], "a.ts", undefined), false);
});
