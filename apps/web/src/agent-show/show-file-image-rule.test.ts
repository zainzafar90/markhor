import assert from "node:assert/strict";
import { test } from "node:test";

import { imageIsRow } from "./show-file-image-rule.ts";
import { MAX_IMAGE_BYTES } from "./show-tool-output.ts";

test("only an image known too big up front is a row", () => {
  assert.equal(imageIsRow({ size: MAX_IMAGE_BYTES }), false);
  assert.equal(imageIsRow({ size: MAX_IMAGE_BYTES + 1 }), true);
  assert.equal(imageIsRow({ size: 0 }), false);
});
