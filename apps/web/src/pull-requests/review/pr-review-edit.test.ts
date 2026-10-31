import assert from "node:assert/strict";
import { test } from "node:test";

import { reviewEditBlock } from "./pr-review-edit.ts";

test("pending submit or discard refuses line edits with an explicit busy message", () => {
  assert.match(reviewEditBlock(true, true) ?? "", /Wait/);
  assert.match(reviewEditBlock(false, false) ?? "", /Reading/);
  assert.equal(reviewEditBlock(true, false), null);
});
