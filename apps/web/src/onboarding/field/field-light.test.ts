import assert from "node:assert/strict";
import { test } from "node:test";

import { cellLevel } from "./field-frame.ts";
import { follow, glareAt, glareGain, pointerGain } from "./field-light.ts";
import { CELL, fieldSpec } from "./field-spec.ts";

const SPEC = fieldSpec("welcome", 1440, 900);

test("a glare sweeps now and then, and the field rests between sweeps", () => {
  assert.equal(glareAt(0, 1440, 900), null);
  assert.notEqual(glareAt(2, 1440, 900), null);
  assert.equal(glareAt(5, 1440, 900), null);
  assert.notEqual(glareAt(9, 1440, 900), null);
});

test("a glare moves forward across one sweep", () => {
  const early = glareAt(1.6, 1440, 900) ?? 0;
  const late = glareAt(3.4, 1440, 900) ?? 0;

  assert.ok(late > early);
});

test("a glare lights only near its band", () => {
  assert.ok(glareGain(500, 500, 0) > glareGain(500, 900, 0));
  assert.equal(glareGain(null, 500, 0), 0);
});

test("the pointer lights cells near it, not far ones", () => {
  const pointer = { x: 200, y: 700, a: 1 };

  assert.ok(pointerGain(pointer, 200, 700) > pointerGain(pointer, 600, 700) * 10);
  assert.equal(pointerGain(null, 200, 700), 0);
});

test("a lit cell under the pointer is brighter than without it", () => {
  const col = Math.round(200 / CELL);
  const row = Math.round(780 / CELL);
  const dark = cellLevel(SPEC, col, row, 0).level;
  const lit = cellLevel(SPEC, col, row, 0, { pointer: { x: 200, y: 780, a: 1 }, glare: null });

  assert.ok(lit.level > dark);
});

test("the light chases the pointer and fades once it leaves", () => {
  const start = { x: 0, y: 0, a: 1 };
  const chased = follow(start, { x: 100, y: 0 }, true, 0.1);
  const gone = follow(start, { x: 0, y: 0 }, false, 1);

  assert.ok(chased.x > 0 && chased.x < 100);
  assert.ok(gone.a < 0.1);
});
