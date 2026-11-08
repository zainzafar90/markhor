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
    exportBytes: 1_340_000,
    storedBytes: 1_300_000,
    redactMs: 20,
    chunkGzipBytes: 9_000,
    builderGzipBytes: 42_000,
    firstLoadHasDialog: false,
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
    assert.deepEqual(failing({ exportBytes: 2_000_000 }), [
      "Export size against the stored text, 10,000 blocks",
    ]);
  });

  it("fail an export past 5 MiB", () => {
    assert.deepEqual(failing({ exportBytes: 6_000_000, storedBytes: 5_900_000 }), [
      "Export size, 10,000 blocks",
    ]);
  });

  it("fail an export of nothing as too small to judge", () => {
    assert.deepEqual(failing({ exportBytes: 0, storedBytes: 0 }), [
      "Export size against the stored text, 10,000 blocks",
      "Export size, 10,000 blocks",
    ]);
  });

  it("fail slow redaction", () => {
    assert.deepEqual(failing({ redactMs: 90 }), ["Redaction of 1 MiB of text"]);
  });

  it("fail a dialog chunk past 20 KiB gzip", () => {
    assert.deepEqual(failing({ chunkGzipBytes: 21_000 }), ["Share dialog chunk, gzip"]);
  });

  it("fail dialog code that landed in the first load", () => {
    assert.deepEqual(failing({ firstLoadHasDialog: true }), [
      "Share dialog code in the first load",
    ]);
  });
});
