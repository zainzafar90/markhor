import assert from "node:assert/strict";
import { test } from "node:test";

import { shellResizeWidth } from "./shell-resize.ts";

test("dragged widths reserve the chat floor and the other column", () => {
  assert.equal(shellResizeWidth(500, 242, 400, 1120, 480, 48 + 320), 272);
  assert.equal(shellResizeWidth(500, 320, 780, 1120, 480, 268 + 48), 324);
  assert.equal(shellResizeWidth(100, 242, 400, 1600, 480, 320), 242);
});

test("shrinking the viewport wins over a panel minimum", () => {
  assert.equal(shellResizeWidth(780, 360, 780, 800, 480, 268 + 48), 4);
  assert.equal(shellResizeWidth(780, 360, 780, 640, 480, 268 + 48), 0);
});
