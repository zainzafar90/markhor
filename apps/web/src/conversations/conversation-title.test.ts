import assert from "node:assert/strict";
import { test } from "node:test";

import { titleProblem } from "./conversation-title.ts";

test("a rename needs 1 to 120 characters after trimming", () => {
  assert.equal(titleProblem("  Plan  "), null);
  assert.equal(titleProblem("y".repeat(120)), null);
  assert.equal(titleProblem("é".repeat(120)), null);
  assert.match(titleProblem("   ") ?? "", /empty/);
  assert.match(titleProblem("y".repeat(121)) ?? "", /120/);
});

test("a rename rejects control characters", () => {
  assert.match(titleProblem("bell\u0007") ?? "", /control/);
  assert.match(titleProblem("two\nlines") ?? "", /control/);
});
