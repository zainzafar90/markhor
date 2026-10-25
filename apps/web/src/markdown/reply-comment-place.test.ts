import assert from "node:assert/strict";
import { test } from "node:test";

import { isOnScreen, placePopover } from "./reply-comment-place.ts";

const view = { width: 400, height: 800 };
const size = { width: 160, height: 36 };

test("the button sits below the last line, centred on it", () => {
  const out = placePopover({ left: 100, top: 200, right: 300, bottom: 220 }, size, view, 8);

  assert.deepEqual(out, { left: 120, top: 228 });
});

test("the button stays 8px from the left and right edges", () => {
  assert.equal(placePopover({ left: 0, top: 0, right: 20, bottom: 20 }, size, view, 8).left, 8);
  assert.equal(
    placePopover({ left: 380, top: 0, right: 400, bottom: 20 }, size, view, 8).left,
    400 - 160 - 8,
  );
});

test("with no room below the button flips above the line", () => {
  const out = placePopover({ left: 100, top: 760, right: 300, bottom: 780 }, size, view, 8);

  assert.equal(out.top, 760 - 8 - 36);
});

test("a bigger touch gap keeps the button clear of the selection handles", () => {
  const out = placePopover({ left: 100, top: 200, right: 300, bottom: 220 }, size, view, 28);

  assert.equal(out.top, 248);
});

test("a viewport narrower than the button pins it to the left edge", () => {
  const out = placePopover(
    { left: 0, top: 0, right: 10, bottom: 10 },
    size,
    { width: 100, height: 800 },
    8,
  );

  assert.equal(out.left, 8);
});

test("a selection scrolled above or below the viewport is off screen", () => {
  const box = { left: 10, top: 0, right: 50, bottom: 20 };

  assert.equal(isOnScreen(box, view), true);
  assert.equal(isOnScreen({ ...box, top: -40, bottom: -20 }, view), false);
  assert.equal(isOnScreen({ ...box, top: 900, bottom: 920 }, view), false);
});
