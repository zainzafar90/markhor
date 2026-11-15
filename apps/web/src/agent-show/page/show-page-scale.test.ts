import assert from "node:assert/strict";
import { test } from "node:test";

import { STILL_HEIGHT, STILL_WIDTH, stillScale } from "./show-page-scale.ts";

test("a 320 px card scales the 1280 px still to one quarter", () => {
  assert.equal(stillScale(320), 0.25);
});

test("an unmeasured box has no scale", () => {
  assert.equal(stillScale(0), null);
});

test("the logical size keeps the 16:10 card ratio", () => {
  assert.equal(STILL_WIDTH / STILL_HEIGHT, 16 / 10);
});
