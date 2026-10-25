import assert from "node:assert/strict";
import { test } from "node:test";

import { keyboardVisibleHeightPx } from "./visual-viewport-height.ts";

test("a keyboard that covers the page shrinks the app to the visible part", () => {
  assert.equal(keyboardVisibleHeightPx(420.4, 812, 1), 420);
});

test("no keyboard leaves the app at 100dvh, so desktop resizes write nothing", () => {
  assert.equal(keyboardVisibleHeightPx(812, 812, 1), null);
});

test("pinch zoom also shrinks the visual viewport but must not resize the app", () => {
  assert.equal(keyboardVisibleHeightPx(406, 812, 2), null);
});
