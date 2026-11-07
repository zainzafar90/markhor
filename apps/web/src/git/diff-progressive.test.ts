import assert from "node:assert/strict";
import { test } from "node:test";

import { nextCount } from "./diff-progressive.ts";

test("slices grow by the step and stop at the total", () => {
  assert.equal(nextCount(300, 1_427, 300), 600);
  assert.equal(nextCount(1_200, 1_427, 300), 1_427);
  assert.equal(nextCount(1_427, 1_427, 300), 1_427);
});
