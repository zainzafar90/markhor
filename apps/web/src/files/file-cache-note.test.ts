import assert from "node:assert/strict";
import { test } from "node:test";

import { fileCacheNote } from "./file-cache-note.ts";

test("offline files disclose the date and time of their cached contents", () => {
  const at = Date.parse("2026-10-29T10:00:00Z");

  assert.equal(fileCacheNote(false, at), null);
  assert.equal(fileCacheNote(true, 0), null);
  assert.equal(fileCacheNote(true, at), `Offline · file read ${new Date(at).toLocaleString()}`);
});
