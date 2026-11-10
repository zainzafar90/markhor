import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../../send/send-test-kit.ts";
import { readPreviewWidth } from "./preview-width-store.ts";

test("no stored width reads as full", () => {
  assert.equal(readPreviewWidth(memoryStorage()), "full");
  assert.equal(readPreviewWidth(null), "full");
});

test("a stored width is read back", () => {
  const storage = memoryStorage();
  storage.setItem("markhor.preview.width", "tablet");

  assert.equal(readPreviewWidth(storage), "tablet");
});

test("an unknown stored width reads as full", () => {
  const storage = memoryStorage();
  storage.setItem("markhor.preview.width", "wide");

  assert.equal(readPreviewWidth(storage), "full");
});
