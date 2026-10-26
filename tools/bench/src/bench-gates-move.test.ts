import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { moveGates } from "./bench-gates-move.ts";
import type { MoveResult } from "./scenario-move.ts";

function measured(overrides: Partial<MoveResult> = {}): MoveResult {
  return {
    turns: 1_000,
    previewMs: [40, 50, 60],
    moveMs: 4_000,
    moved: true,
    hubRssBeforeKib: 30_000,
    hubRssMaxKib: 45_000,
    headBefore: 100,
    headAfter: 100,
    sourceUnlocked: true,
    ...overrides,
  };
}

const failing = (overrides: Partial<MoveResult>): string[] =>
  moveGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("move gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail a slow dry run", () => {
    assert.deepEqual(failing({ previewMs: [900, 1_100, 1_300] }), [
      "Dry run, hub to two peers on loopback (server)",
    ]);
  });

  it("fail a move past ten seconds", () => {
    assert.equal(failing({ moveMs: 10_500 }).length, 1);
  });

  it("fail a move that did not commit", () => {
    assert.equal(failing({ moved: false }).length, 1);
  });

  it("fail hub memory that grows past 32 MiB", () => {
    assert.deepEqual(failing({ hubRssMaxKib: 30_000 + 40 * 1024 }), [
      "Hub RSS growth while it relays the move",
    ]);
  });

  it("fail a source whose journal moved or that stayed locked", () => {
    const name = "Source after a target killed mid copy: journal head and lock";

    assert.deepEqual(failing({ headAfter: 101 }), [name]);
    assert.deepEqual(failing({ sourceUnlocked: false }), [name]);
  });
});
