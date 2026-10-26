import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { handoffGates } from "./bench-gates-handoff.ts";
import type { HandoffResult } from "./scenario-handoff.ts";

function measured(overrides: Partial<HandoffResult> = {}): HandoffResult {
  return {
    turns: 1_000,
    buildMs: [20, 30, 40],
    chipMs: [40, 50, 60],
    extraMs: 25,
    briefBytes: 60_000,
    briefTokens: 15_000,
    budgetTokens: 16_000,
    promptMatchesChip: true,
    ...overrides,
  };
}

const failing = (overrides: Partial<HandoffResult>): string[] =>
  handoffGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("handoff gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail a slow brief build", () => {
    assert.deepEqual(failing({ buildMs: [200, 220, 240] }), [
      "Brief of a 1,000-turn chat (server)",
    ]);
  });

  it("fail a slow pick to chip", () => {
    assert.deepEqual(failing({ chipMs: [250, 260, 270] }), [
      "Pick an agent to the chip with the brief size (server)",
    ]);
  });

  it("fail extra time past the build target", () => {
    assert.deepEqual(failing({ extraMs: 300 }), [
      "Extra time before the first prompt, against a plain send",
    ]);
  });

  it("fail a brief over the budget", () => {
    assert.deepEqual(failing({ briefBytes: 70_000 }), ["Brief size against the budget"]);
  });

  it("fail an empty brief as nothing to judge", () => {
    assert.deepEqual(failing({ briefBytes: 0 }), ["Brief size against the budget"]);
  });

  it("fail a prompt that differs from the chip", () => {
    assert.deepEqual(failing({ promptMatchesChip: false }), [
      "The agent is sent exactly the text the chip showed",
    ]);
  });
});
