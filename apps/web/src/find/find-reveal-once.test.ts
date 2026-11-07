import assert from "node:assert/strict";
import { test } from "node:test";

import { shouldReveal } from "./find-reveal-once.ts";

test("a token reveals once, a new token reveals again", () => {
  assert.equal(shouldReveal(null, 1), true);
  assert.equal(shouldReveal(1, 1), false);
  assert.equal(shouldReveal(1, 2), true);
});
