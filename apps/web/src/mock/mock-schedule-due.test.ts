import assert from "node:assert/strict";
import { test } from "node:test";

import type { Schedule } from "../contract/schedule/schedule-plan-contract.ts";
import { nextDueAt } from "./mock-schedule-due.ts";

const WEEKDAYS = [1, 2, 3, 4, 5];

test("a weekday 09:00 task skips the weekend, so Sunday evening waits for Monday", () => {
  /* Sunday 2026-11-01 18:00 UTC, London is on GMT */
  const now = Date.parse("2026-11-01T18:00:00Z");
  const due = nextDueAt(
    { kind: "at_time", time: "09:00", weekdays: WEEKDAYS },
    "Europe/London",
    now,
  );

  assert.equal(due, "2026-11-02T09:00:00Z");
});

test("the wall time holds across the autumn clock change, so 09:00 is 09:00 on both sides", () => {
  const before = Date.parse("2026-10-31T00:00:00Z");
  const after = Date.parse("2026-11-01T15:00:00Z");
  const schedule: Schedule = { kind: "at_time", time: "09:00", weekdays: [] };

  assert.equal(nextDueAt(schedule, "America/New_York", before), "2026-10-31T13:00:00Z");
  assert.equal(nextDueAt(schedule, "America/New_York", after), "2026-11-02T14:00:00Z");
});

test("today's time that has passed rolls to the next allowed day", () => {
  const now = Date.parse("2026-10-27T10:00:00Z");
  const due = nextDueAt({ kind: "at_time", time: "09:00", weekdays: [] }, "UTC", now);

  assert.equal(due, "2026-10-28T09:00:00Z");
});

test("a one-off in the past has nothing due", () => {
  const now = Date.parse("2026-10-28T00:00:00Z");

  assert.equal(nextDueAt({ kind: "once", at: "2026-10-27T14:20" }, "UTC", now), null);
});

test("a one-off in the future is read in its own zone", () => {
  const now = Date.parse("2026-10-26T00:00:00Z");

  assert.equal(
    nextDueAt({ kind: "once", at: "2026-10-27T14:20" }, "America/New_York", now),
    "2026-10-27T18:20:00Z",
  );
});

test("every-N is due one interval from now", () => {
  const now = Date.parse("2026-10-26T00:00:00Z");

  assert.equal(nextDueAt({ kind: "every", minutes: 30 }, "UTC", now), "2026-10-26T00:30:00Z");
});
