import assert from "node:assert/strict";
import { test } from "node:test";

import { nextCount, revealedCount } from "./diff-progressive.ts";

test("a clicked file mounts everything through it and never unmounts", () => {
  assert.equal(revealedCount(5, 1_000, 99), 100);
  assert.equal(revealedCount(400, 1_000, 99), 400);
  assert.equal(revealedCount(5, 20, 99), 20);
});

test("slices grow by the step and stop at the total", () => {
  assert.equal(nextCount(300, 1_427, 300), 600);
  assert.equal(nextCount(1_200, 1_427, 300), 1_427);
  assert.equal(nextCount(1_427, 1_427, 300), 1_427);
});
