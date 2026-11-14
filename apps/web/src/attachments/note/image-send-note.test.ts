import assert from "node:assert/strict";
import { test } from "node:test";

import { imageSendNote } from "./image-send-note.ts";

test("the mark shows only when images are not sent as images, or cannot be read", () => {
  assert.equal(imageSendNote(true, false), null);
  assert.equal(imageSendNote(null, false), null);
  assert.match(imageSendNote(false, false) ?? "", /cannot read images/);
  assert.match(imageSendNote(true, true) ?? "", /saved path/);
  assert.match(imageSendNote(false, true) ?? "", /saved path/);
});
