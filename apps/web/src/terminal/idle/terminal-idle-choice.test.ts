import assert from "node:assert/strict";
import { test } from "node:test";

import { asIdleHours, idleChoices } from "./terminal-idle-choice.ts";

test("the presets include 12 hours and read as hours or days", () => {
  const labels = idleChoices(12).map((choice) => choice.label);

  assert.deepEqual(labels, ["1 hour", "4 hours", "12 hours", "1 day", "3 days", "7 days"]);
});

test("a saved value off the presets is added in order, so the select can show it", () => {
  const values = idleChoices(6).map((choice) => choice.value);

  assert.deepEqual(values, ["1", "4", "6", "12", "24", "72", "168"]);
});

test("only a whole positive number of hours is accepted", () => {
  assert.equal(asIdleHours("24"), 24);
  assert.equal(asIdleHours("0"), null);
  assert.equal(asIdleHours("1.5"), null);
  assert.equal(asIdleHours("soon"), null);
});
