import assert from "node:assert/strict";
import { test } from "node:test";

import type { Tile, TileState } from "../attachment-tile.ts";
import { tileOpening } from "./tile-open.ts";

function tile(patch: Partial<Tile>, state: TileState = { kind: "ready" }): Tile {
  return {
    id: "a1",
    name: "shot.png",
    size: 10,
    kind: "image",
    mime: "image/png",
    width: 4,
    height: 3,
    preview: null,
    serverThumbnail: true,
    state,
    ...patch,
  };
}

test("a ready image opens from the server", () => {
  const opening = tileOpening(tile({ preview: "blob:x" }));

  assert.equal(opening?.localUrl, null);
  assert.equal(opening?.image.attachment_id, "a1");
});

test("an uploading image opens from its local bytes", () => {
  const opening = tileOpening(tile({ preview: "blob:x" }, { kind: "uploading", sent: 1 }));

  assert.equal(opening?.localUrl, "blob:x");
});

test("no local bytes and not uploaded: nothing opens", () => {
  assert.equal(tileOpening(tile({}, { kind: "preparing" })), null);
});

test("a file tile never opens", () => {
  assert.equal(tileOpening(tile({ kind: "file", mime: "text/plain" })), null);
});
