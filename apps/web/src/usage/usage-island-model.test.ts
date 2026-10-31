import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentLimits } from "../contract/agent/usage-limits-contract.ts";
import { islandView, resetShort, updatedText } from "./usage-island-model.ts";

const NOW = Date.parse("2026-10-29T12:00:00Z");
const HOUR = 3_600_000;
const at = (offset: number): string => new Date(NOW + offset).toISOString();

function agent(harness: "claude" | "codex", fractions: Array<number | null>): AgentLimits {
  return {
    harness,
    source: "reported",
    latest: {
      harness,
      plan: null,
      observed_at: at(-5 * 60_000),
      windows: fractions.map((used_fraction, index) => ({
        id: `w${index}`,
        label: index === 0 ? "5-hour" : "Weekly",
        used_fraction,
        resets_at: at(2.2 * HOUR),
      })),
    },
  };
}

test("the most used 5-hour window leads; the rest follow", () => {
  const view = islandView([agent("claude", [0.62, 0.31]), agent("codex", [0.94])], NOW);

  assert.equal(view?.primary.harness, "codex");
  assert.equal(view?.primary.percent, 94);
  assert.deepEqual(
    view?.others.map((limit) => limit.label),
    ["Claude Code 5-hour", "Claude Code weekly"],
  );
});

test("no reading means no island", () => {
  const silent: AgentLimits = { harness: "pi", latest: null, source: "unsupported" };

  assert.equal(islandView([silent], NOW), null);
  assert.equal(islandView([agent("claude", [null])], NOW), null);
});

test("reset and updated text", () => {
  assert.equal(resetShort({ kind: "ahead", iso: "", text: "2h 12m" }), "2h 12m");
  assert.equal(resetShort({ kind: "passed", iso: "" }), "reset");
  assert.equal(resetShort({ kind: "unknown" }), "—");
  assert.equal(updatedText(at(-5 * 60_000), NOW), "Updated 5m ago");
  assert.equal(updatedText(at(-1_000), NOW), "Updated just now");
});
