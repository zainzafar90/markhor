import assert from "node:assert/strict";
import { test } from "node:test";

import {
  formatSnoozeInput,
  parseSnoozeInput,
  snoozeAfter,
  snoozeDurationLabel,
} from "./snooze-presets.ts";

test("parses units, sorts and removes repeats", () => {
  assert.deepEqual(parseSnoozeInput("2h, 30m, 120, 1d"), { kind: "ok", minutes: [30, 120, 1440] });
});

test("rejects junk, out of range and too many", () => {
  assert.equal(parseSnoozeInput("soon").kind, "invalid");
  assert.equal(parseSnoozeInput("0m").kind, "invalid");
  assert.equal(parseSnoozeInput("8d").kind, "invalid");
  assert.equal(parseSnoozeInput("1m,2m,3m,4m,5m").kind, "invalid");
  assert.equal(parseSnoozeInput("-5m").kind, "invalid");
});

test("labels and the field text round trip", () => {
  assert.equal(snoozeDurationLabel(60), "1 hour");
  assert.equal(snoozeDurationLabel(90), "90 minutes");
  assert.equal(snoozeDurationLabel(2880), "2 days");
  assert.equal(formatSnoozeInput([30, 120, 1440]), "30m, 2h, 1d");
});

test("wake time is minutes after now", () => {
  assert.equal(snoozeAfter(30, 0), new Date(30 * 60 * 1000).toISOString());
});
