import assert from "node:assert/strict";
import { test } from "node:test";

import { clampScale, fitView, pinchRatio, zoomAt, type View } from "./rich-zoom-math.ts";

test("fit centres the picture and never magnifies a small one past its size", () => {
  assert.deepEqual(fitView({ w: 200, h: 100 }, { w: 400, h: 400 }), { scale: 1, x: 100, y: 150 });
  assert.deepEqual(fitView({ w: 800, h: 400 }, { w: 400, h: 400 }), { scale: 0.5, x: 0, y: 100 });
});

test("zooming at a point keeps that point of the picture under the pointer", () => {
  const view: View = { scale: 1, x: 10, y: 20 };
  const next = zoomAt(view, 2, { x: 110, y: 120 });
  /* picture point under the pointer before and after */
  const before = { x: (110 - view.x) / view.scale, y: (120 - view.y) / view.scale };
  const after = { x: (110 - next.x) / next.scale, y: (120 - next.y) / next.scale };

  assert.equal(next.scale, 2);
  assert.deepEqual(after, before);
});

test("scale stays within the limits however hard the wheel or pinch pushes", () => {
  assert.equal(clampScale(0.001), 0.1);
  assert.equal(clampScale(500), 8);
  assert.equal(zoomAt({ scale: 8, x: 0, y: 0 }, 2, { x: 0, y: 0 }).scale, 8);
  assert.equal(zoomAt({ scale: 0.1, x: 0, y: 0 }, 0.5, { x: 0, y: 0 }).scale, 0.1);
});

test("a pinch ratio is the new finger gap over the old one, and a zero gap is no change", () => {
  assert.equal(pinchRatio(100, 150), 1.5);
  assert.equal(pinchRatio(0, 150), 1);
});
