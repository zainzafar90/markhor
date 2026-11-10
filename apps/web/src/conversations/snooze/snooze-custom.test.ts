import assert from "node:assert/strict";
import { test } from "node:test";

import { customSnoozeUntil, localInputValue } from "./snooze-custom.ts";

const NOW = new Date(2026, 9, 25, 10, 0).getTime();

test("a future local time becomes its instant", () => {
  assert.equal(
    customSnoozeUntil("2026-10-26T09:30", NOW),
    new Date(2026, 9, 26, 9, 30).toISOString(),
  );
});

test("past, rolled-over and malformed values are refused", () => {
  assert.equal(customSnoozeUntil("2026-10-25T09:00", NOW), null);
  assert.equal(customSnoozeUntil("2026-02-31T09:00", NOW), null);
  assert.equal(customSnoozeUntil("tomorrow", NOW), null);
  assert.equal(customSnoozeUntil("", NOW), null);
});

test("the input value is local, to the minute", () => {
  assert.equal(localInputValue(NOW), "2026-10-25T10:00");
});
