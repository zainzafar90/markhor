import assert from "node:assert/strict";
import { test } from "node:test";

import {
  dayFromWord,
  parseAtToken,
  resolveSpec,
  snoozeMenu,
  snoozeUntilNow,
} from "./snooze-spec.ts";

/* Sunday 25 Oct 2026, 10:00 local */
const NOW = new Date(2026, 9, 25, 10, 0).getTime();

test("day and time tokens parse, short names too", () => {
  assert.deepEqual(parseAtToken("mon 9:00"), { kind: "at", day: "monday", time: "09:00" });
  assert.deepEqual(parseAtToken("Tomorrow 18:30"), { kind: "at", day: "tomorrow", time: "18:30" });
  assert.equal(parseAtToken("funday 09:00"), null);
  assert.equal(parseAtToken("mon 25:00"), null);
  assert.equal(dayFromWord("tu"), null);
});

test("a weekday is its next one, never today", () => {
  const sunday = resolveSpec({ kind: "at", day: "sunday", time: "18:00" }, NOW);
  const monday = resolveSpec({ kind: "at", day: "monday", time: "09:00" }, NOW);

  assert.equal(sunday?.until, new Date(2026, 10, 1, 18, 0).toISOString());
  assert.equal(monday?.until, new Date(2026, 9, 26, 9, 0).toISOString());
  assert.equal(monday?.label, "Snooze until Monday 09:00");
});

test("a today time that has passed is left out", () => {
  assert.equal(resolveSpec({ kind: "at", day: "today", time: "09:00" }, NOW), null);
  assert.equal(
    resolveSpec({ kind: "at", day: "today", time: "18:00" }, NOW)?.until,
    new Date(2026, 9, 25, 18, 0).toISOString(),
  );
});

test("the menu is soonest first and drops same-minute repeats", () => {
  const menu = snoozeMenu(
    [
      { kind: "at", day: "tomorrow", time: "09:00" },
      { kind: "after", minutes: 60 },
      { kind: "at", day: "today", time: "11:00" },
      { kind: "at", day: "today", time: "08:00" },
    ],
    NOW,
  );

  assert.deepEqual(
    menu.map((item) => item.label),
    ["Snooze for 1 hour", "Snooze until tomorrow 09:00"],
  );
});

test("a snooze deadline follows the click time, not the menu time", () => {
  const specs = [{ kind: "after", minutes: 60 }] as const;
  const [item] = snoozeMenu(specs, 0);

  assert.ok(item);
  assert.equal(snoozeUntilNow(specs, item, 30 * 60_000), "1970-01-01T01:30:00.000Z");
});
