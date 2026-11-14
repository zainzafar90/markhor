import assert from "node:assert/strict";
import { test } from "node:test";

import type { Tile } from "../attachment-tile.ts";
import { extensionLabel, isBadTile, tileLabel } from "./tile-label.ts";

const tile: Tile = {
  id: "a",
  name: "notes.md",
  size: 1536,
  kind: "file",
  mime: "text/markdown",
  width: null,
  height: null,
  preview: null,
  serverThumbnail: false,
  state: { kind: "ready" },
};

test("the extension label is short and upper case", () => {
  assert.equal(extensionLabel("report.final.pdf"), "PDF");
  assert.equal(extensionLabel("Makefile"), "FILE");
  assert.equal(extensionLabel("archive.torrentfile"), "FILE");
});

test("the label carries the name, size and any state", () => {
  assert.equal(tileLabel(tile), "notes.md, 1.5 KB");
  assert.equal(
    tileLabel({ ...tile, state: { kind: "failed", reason: "Network error" } }),
    "notes.md, 1.5 KB. Network error",
  );
});

test("refused, failed and lost tiles are bad", () => {
  assert.equal(isBadTile(tile), false);
  assert.equal(isBadTile({ ...tile, state: { kind: "lost" } }), true);
});
