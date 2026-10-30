import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFrame, cellLevel, ditherOn, STEPS } from "./field-frame.ts";
import { fieldAnimates, frameDue } from "./field-loop.ts";
import { CELL, fieldSpec } from "./field-spec.ts";

const SPEC = fieldSpec("welcome", 1440, 900);

test("a cell count follows the size, one cell per eight pixels", () => {
  assert.equal(SPEC.cols, 1440 / CELL);
  assert.equal(SPEC.rows, Math.ceil(900 / CELL));
});

test("the same time gives the same frame, so a still frame is stable", () => {
  const a = buildFrame(SPEC, 0);
  const b = buildFrame(SPEC, 0);

  assert.deepEqual(a.step, b.step);
  assert.deepEqual(a.hue, b.hue);
});

test("a later time moves the field", () => {
  const a = buildFrame(SPEC, 0);
  const b = buildFrame(SPEC, 6);

  assert.notDeepEqual(a.step, b.step);
});

test("every drawn step is within the alpha ladder", () => {
  const frame = buildFrame(SPEC, 1);

  assert.ok(frame.step.every((step) => step <= STEPS));
  assert.ok(frame.step.some((step) => step > 0));
});

test("the clear over the copy keeps the field quieter than its pool", () => {
  const pool = cellLevel(SPEC, Math.round(720 / CELL), Math.round(180 / CELL), 0).level;
  const copy = cellLevel(SPEC, Math.round(720 / CELL), Math.round(600 / CELL), 0).level;

  assert.ok(copy < pool);
});

test("dither: no level is never on, a full level is always on", () => {
  for (let col = 0; col < 4; col++) {
    for (let row = 0; row < 4; row++) {
      assert.equal(ditherOn(0, col, row), false);
      assert.equal(ditherOn(1, col, row), true);
    }
  }
});

test("the field scales with the window, so shapes keep their place", () => {
  const small = fieldSpec("welcome", 720, 450);

  assert.equal(small.pools[0]?.x, 360);
  assert.equal(small.pools[0]?.r, 130);
});

test("it animates only when seen, in focus and motion is welcome", () => {
  const play = { hidden: false, focused: true, reducedMotion: false };

  assert.equal(fieldAnimates(play), true);
  assert.equal(fieldAnimates({ ...play, hidden: true }), false);
  assert.equal(fieldAnimates({ ...play, focused: false }), false);
  assert.equal(fieldAnimates({ ...play, reducedMotion: true }), false);
});

test("frames come at about twenty-four a second", () => {
  assert.equal(frameDue(0, null), true);
  assert.equal(frameDue(30, 0), false);
  assert.equal(frameDue(42, 0), true);
});
