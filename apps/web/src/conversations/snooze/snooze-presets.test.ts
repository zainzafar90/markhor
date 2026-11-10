import assert from "node:assert/strict";
import { test } from "node:test";

import { formatSnoozeInput, parseSnoozeInput } from "./snooze-presets.ts";
import { durationLabel, resolveSpec } from "./snooze-spec.ts";

test("parses units and times, removes repeats, keeps order", () => {
  assert.deepEqual(parseSnoozeInput("2h, 30m, 120, mon 9:00"), {
    kind: "ok",
    presets: [
      { kind: "after", minutes: 120 },
      { kind: "after", minutes: 30 },
      { kind: "at", day: "monday", time: "09:00" },
    ],
  });
});

test("rejects junk, out of range and too many", () => {
  assert.equal(parseSnoozeInput("soon").kind, "invalid");
  assert.equal(parseSnoozeInput("0m").kind, "invalid");
  assert.equal(parseSnoozeInput("8d").kind, "invalid");
  assert.equal(parseSnoozeInput("1m,2m,3m,4m,5m,6m,7m,8m,9m").kind, "invalid");
  assert.equal(parseSnoozeInput("1m,2m,3m,4m,5m,6m,7m,8m").kind, "ok");
  assert.equal(parseSnoozeInput("-5m").kind, "invalid");
  assert.equal(parseSnoozeInput("mon 24:00").kind, "invalid");
});

test("labels and the field text round trip", () => {
  assert.equal(durationLabel(60), "1 hour");
  assert.equal(durationLabel(90), "90 minutes");
  assert.equal(durationLabel(2880), "2 days");

  const text = "30m, 2h, 1d, tomorrow 09:00, mon 18:30";
  const parsed = parseSnoozeInput(text);

  assert.equal(parsed.kind === "ok" && formatSnoozeInput(parsed.presets), text);
});

test("wake time is minutes after now", () => {
  assert.equal(
    resolveSpec({ kind: "after", minutes: 30 }, 0)?.until,
    new Date(1800000).toISOString(),
  );
});
