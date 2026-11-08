import assert from "node:assert/strict";
import { test } from "node:test";

import type { Tile, TileState } from "../../attachments/attachment-tile.ts";
import { failureMessage } from "../../api/markhor-api.ts";
import { blockedFiles, editFilesGate, filesToSend } from "./resend-edit-files.ts";

function tile(id: string, state: TileState): Tile {
  return {
    id,
    name: `${id}.png`,
    size: 1,
    kind: "image",
    mime: "image/png",
    width: null,
    height: null,
    preview: null,
    serverThumbnail: false,
    state,
  };
}

test("no new files is ready with nothing to add", () => {
  assert.deepEqual(editFilesGate([]), { kind: "ready", ids: [] });
});

test("uploaded files are appended in tray order", () => {
  const tiles = [tile("a", { kind: "ready" }), tile("b", { kind: "ready" })];

  assert.deepEqual(editFilesGate(tiles), { kind: "ready", ids: ["a", "b"] });
});

test("a file still uploading blocks the save", () => {
  const tiles = [tile("a", { kind: "ready" }), tile("b", { kind: "uploading", sent: 1 })];

  assert.equal(editFilesGate(tiles).kind, "blocked");
});

test("a failed, refused or lost file blocks the save", () => {
  for (const state of [
    { kind: "failed", reason: "x" },
    { kind: "refused", reason: "x" },
    { kind: "lost" },
  ] as const) {
    assert.equal(editFilesGate([tile("a", state)]).kind, "blocked");
  }
});

test("an edit sends the kept copies first, then the new files", () => {
  assert.deepEqual(filesToSend(["c1", "c2"], ["n1"], "edited"), ["c1", "c2", "n1"]);
});

test("a retry sends only the kept copies", () => {
  assert.deepEqual(filesToSend(["c1"], ["n1"], null), ["c1"]);
});

test("a blocked gate becomes a refusal that carries its message", () => {
  const result = blockedFiles("Wait for the new files to finish uploading.");

  assert.equal(result.kind, "rejected");
  assert.ok(failureMessage(result, () => undefined).includes("Wait for the new files"));
});
