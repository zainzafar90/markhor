import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { MIB } from "./bench-gate-builders.ts";
import { fileTreeGates } from "./bench-gates-file-tree.ts";
import type { FileTreeResult } from "./scenario-file-tree.ts";

function result(overrides: Partial<FileTreeResult> = {}): FileTreeResult {
  return {
    listed: 25_000,
    buildMs: 20,
    rowsMounted: 40,
    treeBytes: 3 * MIB,
    expandMs: [8, 9, 10],
    filterMs: [12, 14, 16],
    textMs: [90, 100, 110],
    imageMs: [200, 220, 250],
    idleCallsBefore: 0,
    idleCallsAfter: 0,
    idleTimers: 0,
    ...overrides,
  };
}

const failing = (overrides: Partial<FileTreeResult>): string[] =>
  fileTreeGates(result(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("S31 gates", () => {
  it("a run inside every budget passes every gate", () => {
    assert.deepEqual(failing({}), []);
  });

  it("a build with no measure entry fails instead of passing on nothing", () => {
    assert.equal(failing({ buildMs: null }).length, 1);
  });

  it("a slow build, filter, text and image each fail their own gate", () => {
    assert.equal(failing({ buildMs: 41 }).length, 1);
    assert.equal(failing({ filterMs: [31] }).length, 1);
    assert.equal(failing({ textMs: [151] }).length, 1);
    assert.equal(failing({ imageMs: [401] }).length, 1);
  });

  it("a tree that holds more than 8 MiB of heap fails", () => {
    assert.equal(failing({ treeBytes: 9 * MIB }).length, 1);
  });

  it("one file call or one timer while the tab is closed fails the idle gates", () => {
    assert.equal(failing({ idleCallsBefore: 1 }).length, 1);
    assert.equal(failing({ idleCallsAfter: 1 }).length, 1);
    assert.equal(failing({ idleTimers: 1 }).length, 1);
  });
});
