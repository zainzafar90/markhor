import assert from "node:assert/strict";
import { test } from "node:test";

import { movedTooFar } from "./use-long-press.ts";

test("a hold survives a small wobble and a scroll cancels it", () => {
  assert.equal(movedTooFar(3, 4), false);
  assert.equal(movedTooFar(0, 12), true);
});
