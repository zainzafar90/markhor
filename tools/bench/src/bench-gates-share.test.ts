import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { shareGates } from "./bench-gates-share.ts";
import type { ShareResult } from "./scenario-share.ts";

function measured(overrides: Partial<ShareResult> = {}): ShareResult {
  return {
    previewTurns: 1_000,
    previewMs: [120, 130, 150],
    exportBlocks: 10_000,
    exportMs: [700, 720, 800],
    exportBytes: 10_300_000,
    storedBytes: 10_000_000,
    redactMs: 20,
    ...overrides,
  };
}

const failing = (overrides: Partial<ShareResult>): string[] =>
  shareGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("share gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail a slow preview", () => {
    assert.deepEqual(failing({ previewMs: [600, 650, 700] }), [
      "Preview of a 1,000-turn chat (server)",
    ]);
  });

  it("fail a slow full export", () => {
    assert.deepEqual(failing({ exportMs: [1_900, 2_000, 2_100] }), [
      "Full export of a 10,000-block chat, text only (server)",
    ]);
  });

  it("fail an export that grows far past the stored text", () => {
    assert.deepEqual(failing({ exportBytes: 12_000_000 }), [
      "Export size against the stored text, 10,000 blocks",
    ]);
  });

  it("fail an export of nothing as too small to judge", () => {
    assert.deepEqual(failing({ exportBytes: 0, storedBytes: 0 }), [
      "Export size against the stored text, 10,000 blocks",
    ]);
  });

  it("fail slow redaction", () => {
    assert.deepEqual(failing({ redactMs: 90 }), ["Redaction of 1 MiB of text"]);
  });
});
