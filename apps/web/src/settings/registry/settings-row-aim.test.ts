import assert from "node:assert/strict";
import { test } from "node:test";

import { aimAtRow, clearRowAim, takeRowAim } from "./settings-row-aim.ts";

test("an aim is taken once, by its own row only", () => {
  aimAtRow("roundness");

  assert.equal(takeRowAim("terminal-font"), false);
  assert.equal(takeRowAim("roundness"), true);
  assert.equal(takeRowAim("roundness"), false);
});

test("clearing drops a pending aim", () => {
  aimAtRow("roundness");
  clearRowAim();

  assert.equal(takeRowAim("roundness"), false);
});
