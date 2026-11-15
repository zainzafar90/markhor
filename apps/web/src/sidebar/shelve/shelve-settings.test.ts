import assert from "node:assert/strict";
import test from "node:test";

import { settleAfterMs, settleDaysSetting } from "./sidebar-settle-settings.ts";

test("settle days default to three and reject junk", () => {
  assert.equal(settleDaysSetting.parse(null), "3");
  assert.equal(settleDaysSetting.parse("5"), "3");
  assert.equal(settleDaysSetting.parse("14"), "14");
});

test("settle days convert to milliseconds", () => {
  assert.equal(settleAfterMs("1"), 86_400_000);
  assert.equal(settleAfterMs("7"), 7 * 86_400_000);
});
