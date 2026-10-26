import assert from "node:assert/strict";
import { test } from "node:test";

import { describeWeekdays, toggleWeekday } from "./schedule-weekdays.ts";

test("toggling a day adds it in week order, so the list stays comparable", () => {
  assert.deepEqual(toggleWeekday([1, 3], 2), [1, 2, 3]);
  assert.deepEqual(toggleWeekday([], 0), [0]);
});

test("toggling a chosen day removes it, so a chip press undoes itself", () => {
  assert.deepEqual(toggleWeekday([1, 2, 3], 2), [1, 3]);
  assert.deepEqual(toggleWeekday([4], 4), []);
});

test("no days chosen reads as every day, as the server treats it", () => {
  assert.equal(describeWeekdays([]), "Every day");
  assert.equal(describeWeekdays([0, 1, 2, 3, 4, 5, 6]), "Every day");
});

test("Monday to Friday and the weekend get their short names", () => {
  assert.equal(describeWeekdays([1, 2, 3, 4, 5]), "Weekdays");
  assert.equal(describeWeekdays([6, 0]), "Weekends");
});

test("other sets list days Monday first, so Sunday comes last", () => {
  assert.equal(describeWeekdays([0, 3, 1]), "Mon, Wed, Sun");
});
