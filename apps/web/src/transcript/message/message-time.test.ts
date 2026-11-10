import assert from "node:assert/strict";
import { test } from "node:test";

import { messageTime } from "./message-time.ts";

/* local-time dates keep tests zone-independent */
function at(year: number, month: number, day: number, hour = 0, minute = 0, second = 0): Date {
  return new Date(year, month - 1, day, hour, minute, second);
}

const NOW = at(2026, 10, 25, 14, 30, 0);

function label(sent: Date, now: Date = NOW): string | null {
  return messageTime(sent.toISOString(), now.getTime(), "en-GB");
}

test("under a minute reads just now, including a device clock slightly behind", () => {
  assert.equal(label(at(2026, 10, 25, 14, 29, 30)), "just now");
  assert.equal(label(at(2026, 10, 25, 14, 31, 0)), "just now");
});

test("under an hour counts whole minutes", () => {
  assert.equal(label(at(2026, 10, 25, 14, 26, 0)), "4 min");
  assert.equal(label(at(2026, 10, 25, 13, 31, 0)), "59 min");
});

test("earlier today shows the clock time", () => {
  assert.equal(label(at(2026, 10, 25, 9, 3, 0)), "09:03");
});

test("yesterday names the day before the clock time", () => {
  assert.equal(label(at(2026, 10, 24, 14, 3, 0)), "Yesterday 14:03");
});

test("yesterday means the calendar day, not 24 hours", () => {
  const justAfterMidnight = at(2026, 10, 25, 0, 10, 0);

  assert.equal(label(at(2026, 10, 24, 23, 50, 0), justAfterMidnight), "20 min");
  assert.equal(label(at(2026, 10, 24, 22, 0, 0), justAfterMidnight), "Yesterday 22:00");
});

test("older days show day and month, and the year only when it differs", () => {
  assert.equal(label(at(2026, 10, 12, 8, 0, 0)), "12 Oct");
  assert.equal(label(at(2025, 12, 31, 8, 0, 0)), "31 Dec 2025");
});

test("an unreadable time gives no label rather than a wrong one", () => {
  assert.equal(messageTime("not a time", NOW.getTime(), "en-GB"), null);
});

function labelIn(sent: Date, format: "12h" | "24h"): string | null {
  return messageTime(sent.toISOString(), NOW.getTime(), "en-US", format);
}

test("12 and 24 hour formats skip the relative words", () => {
  assert.equal(labelIn(at(2026, 10, 25, 14, 29, 30), "12h"), "02:29 PM");
  assert.equal(labelIn(at(2026, 10, 25, 14, 29, 30), "24h"), "14:29");
});

test("24 hour keeps midnight as 00", () => {
  assert.equal(labelIn(at(2026, 10, 25, 0, 5, 0), "24h"), "00:05");
});

test("yesterday takes the chosen clock", () => {
  assert.equal(labelIn(at(2026, 10, 24, 21, 3, 0), "12h"), "Yesterday 09:03 PM");
});
