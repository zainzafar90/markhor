import assert from "node:assert/strict";
import { test } from "node:test";

import { frameStyle } from "./preview-frame-style.ts";

test("100 percent keeps the plain frame style", () => {
  assert.deepEqual(frameStyle(null, 100), {});
  assert.deepEqual(frameStyle(768, 100), { flex: "none", width: 768, maxWidth: "100%" });
});

test("50 percent doubles the box and halves it back", () => {
  const style = frameStyle(null, 50);

  assert.equal(style.width, "200%");
  assert.equal(style.height, "200%");
  assert.equal(style.transform, "scale(0.5)");
});

test("a width preset divides by the zoom", () => {
  assert.equal(frameStyle(400, 125).width, 320);
});
