import assert from "node:assert/strict";
import { test } from "node:test";

import {
  clampScale,
  fitAll,
  MAX_SCALE,
  MIN_SCALE,
  pinchView,
  revealFrame,
  visibleRect,
  zoomAbout,
  zoomStep,
  type View,
} from "./canvas-zoom.ts";

const HOME: View = { x: 0, y: 0, scale: 1 };

function boardPoint(view: View, screen: { x: number; y: number }): { x: number; y: number } {
  return { x: (screen.x - view.x) / view.scale, y: (screen.y - view.y) / view.scale };
}

test("scale clamps to 25% and 200%", () => {
  assert.equal(clampScale(0.01), MIN_SCALE);
  assert.equal(clampScale(9), MAX_SCALE);
  assert.equal(clampScale(1.5), 1.5);
});

test("zooming keeps the point under the pointer still", () => {
  const view: View = { x: 40, y: -20, scale: 0.8 };
  const at = { x: 300, y: 200 };
  const zoomed = zoomAbout(view, 1.6, at);

  assert.ok(Math.abs(boardPoint(zoomed, at).x - boardPoint(view, at).x) < 1e-9);
  assert.ok(Math.abs(boardPoint(zoomed, at).y - boardPoint(view, at).y) < 1e-9);
  assert.equal(zoomed.scale, 1.6);
});

test("zooming past the limits clamps and still keeps the point", () => {
  const at = { x: 100, y: 100 };
  const top = zoomAbout(HOME, 50, at);
  const bottom = zoomAbout(HOME, 0.001, at);

  assert.equal(top.scale, MAX_SCALE);
  assert.equal(bottom.scale, MIN_SCALE);
  assert.deepEqual(boardPoint(top, at), { x: 100, y: 100 });
});

test("a zoom step at the limit does not move the view", () => {
  const edge: View = { x: 10, y: 10, scale: MAX_SCALE };

  assert.deepEqual(zoomStep(edge, 1, { x: 50, y: 50 }), edge);
});

test("fit all shrinks a big board and centres a small one", () => {
  const big = fitAll({ width: 2000, height: 1000 }, { width: 1000, height: 800 });

  assert.equal(big.scale, 0.5);
  assert.equal(big.x, 0);
  assert.equal(big.y, 150);

  const small = fitAll({ width: 200, height: 100 }, { width: 1000, height: 800 });

  assert.deepEqual(small, { scale: 1, x: 400, y: 350 });
});

test("fit all never goes below 25% and handles nothing to fit", () => {
  assert.equal(fitAll({ width: 40000, height: 100 }, { width: 400, height: 400 }).scale, MIN_SCALE);
  assert.deepEqual(fitAll({ width: 0, height: 0 }, { width: 400, height: 400 }), HOME);
});

test("the visible rectangle is in board pixels", () => {
  assert.deepEqual(visibleRect({ x: -100, y: -50, scale: 0.5 }, { width: 400, height: 200 }), {
    x: 200,
    y: 100,
    w: 800,
    h: 400,
  });
});

test("revealing a tile pans the least and leaves a visible one alone", () => {
  const viewport = { width: 400, height: 300 };
  const frame = { x: 500, y: 100, w: 100, h: 60 };

  assert.deepEqual(revealFrame(HOME, frame, viewport, 16), { x: -216, y: 0, scale: 1 });
  assert.deepEqual(revealFrame(HOME, { ...frame, x: 50 }, viewport, 16), HOME);
});

test("a pinch zooms by the spread and follows the midpoint", () => {
  const from = { center: { x: 200, y: 150 }, distance: 100 };
  const same = pinchView(HOME, from, { center: { x: 220, y: 150 }, distance: 100 });

  assert.deepEqual(same, { x: 20, y: 0, scale: 1 });

  const wider = pinchView(HOME, from, { center: from.center, distance: 150 });

  assert.equal(wider.scale, 1.5);
  assert.deepEqual(boardPoint(wider, from.center), { x: 200, y: 150 });
  assert.deepEqual(pinchView(HOME, { ...from, distance: 0 }, from), HOME);
});
