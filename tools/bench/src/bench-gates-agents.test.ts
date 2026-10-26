import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { agentsGates } from "./bench-gates-agents.ts";
import type { AgentsResult } from "./scenario-agents.ts";

function measured(overrides: Partial<AgentsResult> = {}): AgentsResult {
  return {
    coldMs: [310, 320, 340],
    cachedMs: [2, 3, 4],
    cachedCalls: 0,
    idle: { seconds: 4, calls: 0 },
    updateLagMs: [120, 200, 310],
    updateOutcome: "already_latest",
    callsPerRound: 12,
    ...overrides,
  };
}

const failing = (overrides: Partial<AgentsResult>): string[] =>
  agentsGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("agent CLI gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail a cold open that probes the four CLIs one after another", () => {
    assert.deepEqual(failing({ coldMs: [2_400, 2_500, 2_600] }), [
      "Agents page, cold: four CLIs probed",
    ]);
  });

  it("fail a cached read that is slow", () => {
    assert.deepEqual(failing({ cachedMs: [150, 160, 170] }), ["Agents page, cached"]);
  });

  it("fail a cached open that still ran a CLI", () => {
    assert.deepEqual(failing({ cachedCalls: 3 }), ["CLI calls by cached opens"]);
  });

  it("fail an idle server that ran a CLI", () => {
    assert.deepEqual(failing({ idle: { seconds: 4, calls: 1 } }), ["CLI calls while idle"]);
  });

  it("fail an update whose output arrives late or never ends", () => {
    assert.deepEqual(failing({ updateLagMs: [100, 1_300, 1_400] }), [
      "Update output behind the process",
    ]);
    assert.deepEqual(failing({ updateOutcome: "running" }), ["Update output behind the process"]);
  });
});
