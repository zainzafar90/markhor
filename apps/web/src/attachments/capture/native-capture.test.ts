import assert from "node:assert/strict";
import { test } from "node:test";

import { fileFromNativeCapture } from "./native-capture.ts";

test("empty bytes mean the user cancelled, not a failure", () => {
  assert.equal(fileFromNativeCapture(new ArrayBuffer(0), 1), null);
});

test("bytes become a named PNG file", () => {
  const file = fileFromNativeCapture(new ArrayBuffer(4), 42);

  assert.equal(file?.name, "screenshot-42.png");
  assert.equal(file?.type, "image/png");
  assert.equal(file?.size, 4);
});

test("anything but binary data is an error", () => {
  assert.throws(() => fileFromNativeCapture([1, 2], 1), /no screenshot data/);
});
