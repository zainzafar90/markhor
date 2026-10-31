import assert from "node:assert/strict";
import { test } from "node:test";

import type { LimitsSource } from "../contract/agent/usage-limits-contract.ts";
import { agentLimitsView, durationText, limitLevel, resetState } from "./usage-limit-model.ts";

const NOW = Date.parse("2026-10-25T09:00:00Z");

test("the server's source, not the harness name, decides unknown or unsupported", () => {
  const view = (source: LimitsSource | null) =>
    agentLimitsView({ harness: "claude", latest: null, source }, NOW).kind;

  assert.equal(view("reported"), "unknown");
  assert.equal(view("unsupported"), "unsupported");
  assert.equal(
    agentLimitsView({ harness: "pi", latest: null, source: "reported" }, NOW).kind,
    "unknown",
  );
});

test("an older server without a source reads as unknown, never unsupported", () => {
  assert.equal(
    agentLimitsView({ harness: "opencode", latest: null, source: null }, NOW).kind,
    "unknown",
  );
});

test("an unreported fraction stays null instead of reading as 0%", () => {
  const view = agentLimitsView(
    {
      harness: "claude",
      latest: {
        harness: "claude",
        windows: [
          {
            id: "five_hour",
            label: "5-hour",
            used_fraction: 0.8,
            resets_at: "2026-10-25T11:00:00Z",
          },
          { id: "seven_day_opus", label: "Weekly Opus", used_fraction: null, resets_at: null },
        ],
        plan: null,
        observed_at: "2026-10-25T08:59:00Z",
      },
      source: "reported",
    },
    NOW,
  );

  assert.equal(view.kind, "observed");

  if (view.kind !== "observed") {
    return;
  }

  assert.deepEqual(
    view.windows.map((window) => [window.percent, window.level, window.reset.kind]),
    [
      [80, "warning", "ahead"],
      [null, "ok", "unknown"],
    ],
  );
});

test("a passed reset is flagged so an old reading isn't shown as current", () => {
  assert.deepEqual(resetState("2026-10-25T08:00:00Z", NOW), {
    kind: "passed",
    iso: "2026-10-25T08:00:00Z",
  });
  assert.deepEqual(resetState("not a date", NOW), { kind: "unknown" });
});

test("levels warn at 75% and turn critical at 90%", () => {
  assert.equal(limitLevel(0.74), "ok");
  assert.equal(limitLevel(0.75), "warning");
  assert.equal(limitLevel(0.9), "critical");
  assert.equal(limitLevel(null), "ok");
});

test("durations read as the two largest units", () => {
  assert.equal(durationText(30_000), "<1m");
  assert.equal(durationText(12 * 60_000), "12m");
  assert.equal(durationText((2 * 60 + 14) * 60_000), "2h 14m");
  assert.equal(durationText((73 * 60 + 5) * 60_000), "3d 1h");
});
