import assert from "node:assert/strict";
import test from "node:test";

import {
  actualWidthSize,
  canExpand,
  fitScale,
  fitSize,
  marginFor,
  positionLabel,
  stageBox,
  stepIndex,
  swipeStep,
} from "./lightbox-fit.ts";

const DESKTOP = { width: 1440, height: 900 };

test("margin is 32 on desktop and 16 on a phone", () => {
  assert.equal(marginFor(1440), 32);
  assert.equal(marginFor(390), 16);
});

test("stage box leaves room for caption and arrows", () => {
  assert.deepEqual(stageBox(DESKTOP, false), { width: 1376, height: 808 });
  assert.deepEqual(stageBox(DESKTOP, true), { width: 1376, height: 752 });
  assert.deepEqual(stageBox({ width: 390, height: 800 }, true), { width: 358, height: 684 });
});

test("a small image is never upscaled", () => {
  const box = stageBox(DESKTOP, false);

  assert.equal(fitScale({ width: 100, height: 100 }, box), 1);
  assert.deepEqual(fitSize({ width: 100, height: 100 }, box), { width: 100, height: 100 });
});

test("a wide image fits the width", () => {
  const box = stageBox(DESKTOP, false);

  assert.deepEqual(fitSize({ width: 2752, height: 1000 }, box), { width: 1376, height: 500 });
  assert.equal(canExpand({ width: 2752, height: 1000 }, box), false);
});

test("a tall screenshot fits under half size and can expand", () => {
  const box = stageBox(DESKTOP, false);
  const tall = { width: 1280, height: 7000 };

  assert.equal(canExpand(tall, box), true);
  assert.deepEqual(actualWidthSize(tall, box), { width: 1280, height: 7000 });
  assert.deepEqual(actualWidthSize({ width: 3000, height: 9000 }, box), {
    width: 1376,
    height: 4128,
  });
});

test("stepping stops at both ends", () => {
  assert.equal(stepIndex(0, 3, -1), 0);
  assert.equal(stepIndex(2, 3, 1), 2);
  assert.equal(stepIndex(1, 3, 1), 2);
  assert.equal(stepIndex(1, 3, -1), 0);
});

test("position reads one-based", () => {
  assert.equal(positionLabel(2, 12), "3 / 12");
});

test("swipe needs distance and a mostly horizontal drag", () => {
  assert.equal(swipeStep(-80, 5), 1);
  assert.equal(swipeStep(80, 5), -1);
  assert.equal(swipeStep(20, 0), 0);
  assert.equal(swipeStep(-80, 70), 0);
});
