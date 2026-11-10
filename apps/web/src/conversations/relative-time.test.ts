import assert from "node:assert/strict";
import { test } from "node:test";

import { exactTime, relativeTime } from "./relative-time.ts";

/* local dates, so weekdays match the user */
const NOW = new Date(2026, 9, 24, 12, 0, 0).getTime();

function ago(ms: number): string {
  return new Date(NOW - ms).toISOString();
}

test("recent times read as now, minutes and hours", () => {
  assert.equal(relativeTime(ago(30_000), NOW), "now");
  assert.equal(relativeTime(ago(-5_000), NOW), "now");
  assert.equal(relativeTime(ago(2 * 60_000), NOW), "2m");
  assert.equal(relativeTime(ago(59 * 60_000), NOW), "59m");
  assert.equal(relativeTime(ago(3 * 3_600_000), NOW), "3h");
});

test("this week reads as a weekday, older as a date", () => {
  assert.equal(relativeTime(new Date(2026, 9, 20, 9).toISOString(), NOW), "Tue");
  assert.equal(relativeTime(new Date(2026, 9, 12, 9).toISOString(), NOW), "Oct 12");
  assert.equal(relativeTime(new Date(2025, 9, 12, 9).toISOString(), NOW), "Oct 12, 2025");
});

test("an unreadable time shows nothing rather than a wrong one", () => {
  assert.equal(relativeTime("soon", NOW), null);
  assert.equal(exactTime("soon"), "soon");
  assert.match(exactTime(ago(0)), /2026/);
});

test("clock formats show the time of day within a day", () => {
  assert.equal(relativeTime(ago(3 * 3_600_000), NOW, "24h"), "09:00");
  assert.match(relativeTime(ago(3 * 3_600_000), NOW, "12h") ?? "", /^09:00\s?AM$/);
  assert.equal(
    relativeTime(ago(2 * 3_600_000 * 24), NOW, "24h"),
    relativeTime(ago(2 * 3_600_000 * 24), NOW),
  );
});

test("exact time follows the clock format", () => {
  assert.match(exactTime(ago(0), "24h"), /12:00$/);
  assert.match(exactTime(ago(0), "12h"), /12:00\s?PM$/);
});
