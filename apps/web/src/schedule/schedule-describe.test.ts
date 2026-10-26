import assert from "node:assert/strict";
import { test } from "node:test";

import { describeSchedule, formatClock, formatInstant } from "./schedule-describe.ts";

test("weekday tasks say weekdays and name their zone, since 9:00 means 9:00 there", () => {
  const text = describeSchedule(
    { kind: "at_time", time: "09:00", weekdays: [1, 2, 3, 4, 5] },
    "Europe/London",
  );

  assert.equal(text, "Weekdays at 09:00 (Europe/London)");
});

test("an empty weekday list reads as every day", () => {
  assert.equal(
    describeSchedule({ kind: "at_time", time: "18:30", weekdays: [] }, "UTC"),
    "Every day at 18:30 (UTC)",
  );
});

test("every-N under an hour or not a whole hour stays in minutes", () => {
  assert.equal(describeSchedule({ kind: "every", minutes: 30 }, "UTC"), "Every 30 minutes");
  assert.equal(describeSchedule({ kind: "every", minutes: 90 }, "UTC"), "Every 90 minutes");
});

test("every-N in whole hours reads in hours", () => {
  assert.equal(describeSchedule({ kind: "every", minutes: 60 }, "UTC"), "Every hour");
  assert.equal(describeSchedule({ kind: "every", minutes: 180 }, "UTC"), "Every 3 hours");
});

test("a one-off names its date, time and zone", () => {
  assert.equal(
    describeSchedule({ kind: "once", at: "2026-10-27T14:20" }, "America/New_York"),
    "Once on Oct 27 at 14:20 (America/New_York)",
  );
});

test("a one-off the page cannot read is shown as sent, not guessed", () => {
  assert.equal(describeSchedule({ kind: "once", at: "soon" }, "UTC"), "Once at soon (UTC)");
});

test("an instant shows in the task's zone, so DST cannot shift the wall time", () => {
  assert.equal(formatInstant("2026-10-27T18:20:00Z", "America/New_York"), "Tue 27 Oct, 14:20");
  assert.equal(formatInstant("2026-10-28T09:00:00Z", "Europe/London"), "Wed 28 Oct, 09:00");
});

test("an unknown zone shows the raw instant instead of a wrong time", () => {
  assert.equal(formatInstant("2026-10-28T09:00:00Z", "Mars/Base"), "2026-10-28T09:00:00Z");
});

test("the clock time of a reset is given in the asked zone", () => {
  assert.equal(formatClock("2026-10-27T14:20:00Z", "UTC"), "14:20");
  assert.equal(formatClock("2026-10-27T14:20:00Z", "Asia/Tokyo"), "23:20");
});
