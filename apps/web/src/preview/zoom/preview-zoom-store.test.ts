import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../../send/send-test-kit.ts";
import { readPreviewZoom } from "./preview-zoom-store.ts";

test("no stored zoom reads as 100", () => {
  assert.equal(readPreviewZoom(memoryStorage()), 100);
  assert.equal(readPreviewZoom(null), 100);
});

test("a stored zoom is read back", () => {
  const storage = memoryStorage();
  storage.setItem("markhor.preview.zoom", "75");

  assert.equal(readPreviewZoom(storage), 75);
});

test("an unknown stored zoom reads as 100", () => {
  const storage = memoryStorage();
  storage.setItem("markhor.preview.zoom", "300");

  assert.equal(readPreviewZoom(storage), 100);
});
