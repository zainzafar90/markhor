import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFrame, cellLevel, ditherOn, STEPS } from "./field-frame.ts";
import { fieldAnimates, frameDue } from "./field-loop.ts";
import { goatLevel } from "./field-goat.ts";
import { CELL, fieldSpec } from "./field-spec.ts";

const SLOT = { col: 62, row: 12, cols: 50, rows: 59 };
const SPEC = fieldSpec("welcome", 1440, 900);
const WITH_GOAT = fieldSpec("welcome", 1440, 900, SLOT);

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

function goatCells(): { lit: [number, number][]; off: [number, number][] } {
  const goat = WITH_GOAT.goat;
  const lit: [number, number][] = [];
  const off: [number, number][] = [];

  assert.ok(goat);

  for (let row = 0; row < goat.rows; row++) {
    for (let col = 0; col < goat.cols; col++) {
      (goatLevel(goat, goat.col + col, goat.row + row) > 0 ? lit : off).push([
        goat.col + col,
        goat.row + row,
      ]);
    }
  }

  return { lit, off };
}

test("the goat is drawn where the art is bright and not outside it", () => {
  const frame = buildFrame(WITH_GOAT, 4);
  const { lit, off } = goatCells();
  const rim = lit.filter(([col, row]) => goatLevel(WITH_GOAT.goat, col, row) >= 0.95);
  const on = rim.filter(([col, row]) => (frame.step[row * WITH_GOAT.cols + col] ?? 0) > 0);

  assert.ok(rim.length > 50);
  assert.equal(on.length, rim.length);
  assert.ok(off.length > 0);
  assert.ok(off.every(([col, row]) => cellLevel(WITH_GOAT, col, row, 4).level < 0.2));
});

test("the goat goes through the same dither thresholds as the field", () => {
  const { lit } = goatCells();

  for (const [col, row] of lit.slice(0, 400)) {
    const { level } = cellLevel(WITH_GOAT, col, row, 4);
    const step = buildFrame(WITH_GOAT, 4).step[row * WITH_GOAT.cols + col];

    assert.equal((step ?? 0) > 0, ditherOn(level, col, row));
  }
});

test("the goat sits inside the grid and is centred", () => {
  const goat = WITH_GOAT.goat;

  assert.ok(goat);
  assert.ok(goat.col >= 0 && goat.row >= 0);
  assert.ok(goat.col + goat.cols <= WITH_GOAT.cols && goat.row + goat.rows <= WITH_GOAT.rows);
  assert.ok(Math.abs(goat.col + goat.cols / 2 - (SLOT.col + SLOT.cols / 2)) <= 1);
});

test("the done field has no goat, and neither does a welcome without a slot", () => {
  assert.equal(fieldSpec("done", 1094, 884, SLOT).goat, null);
  assert.equal(SPEC.goat, null);
});

test("the pointer lights the goat's dark planes", () => {
  const goat = WITH_GOAT.goat;

  assert.ok(goat);

  const at = goatCells().lit.find(([col, row]) => goatLevel(goat, col, row) < 0.3);

  assert.ok(at);

  const x = (at[0] + 0.5) * CELL;
  const y = (at[1] + 0.5) * CELL;
  const still = cellLevel(WITH_GOAT, at[0], at[1], 4).level;
  const lit = cellLevel(WITH_GOAT, at[0], at[1], 4, { pointer: { x, y, a: 1 }, glare: null }).level;

  assert.ok(lit > still);
});
