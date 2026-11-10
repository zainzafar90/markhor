import assert from "node:assert/strict";
import { test } from "node:test";

import { effortDisplaySetting, litBars } from "./feel-effort-display.ts";

test("effort display reads known values only", () => {
  assert.equal(effortDisplaySetting.parse("bars"), "bars");
  assert.equal(effortDisplaySetting.parse("label"), "label");
  assert.equal(effortDisplaySetting.parse("loud"), "gauge");
  assert.equal(effortDisplaySetting.parse(null), "gauge");
});

test("lit bars stay within five", () => {
  assert.deepEqual([-1, 0, 2.4, 5, 9].map(litBars), [0, 0, 2, 5, 5]);
});
