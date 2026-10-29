import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_TILT, REST_SPEC, specOf, tiltOf } from "./hero-tilt.ts";

const BOX = { w: 240, h: 240 };

test("no pointer means no tilt and the resting highlight", () => {
  assert.deepEqual(tiltOf(null, BOX), { x: 0, y: 0 });
  assert.deepEqual(specOf(null, BOX), REST_SPEC);
});

test("tilt never passes the limit, however far the pointer is", () => {
  for (const [x, y] of [
    [9000, -9000],
    [-9000, 9000],
    [120, 120],
    [0, 0],
  ] as const) {
    const tilt = tiltOf({ x, y, a: 1 }, BOX);

    assert.ok(Math.abs(tilt.x) <= MAX_TILT + 1e-9);
    assert.ok(Math.abs(tilt.y) <= MAX_TILT + 1e-9);
  }
});

test("the pointer to the right leans the right edge away", () => {
  assert.ok(tiltOf({ x: 600, y: 120, a: 1 }, BOX).y > 0);
  assert.ok(tiltOf({ x: -300, y: 120, a: 1 }, BOX).y < 0);
});

test("a fading pointer fades the tilt with it", () => {
  assert.equal(Math.abs(tiltOf({ x: 600, y: 600, a: 0 }, BOX).x), 0);
});

test("the highlight follows the pointer but stays near the drawing", () => {
  const spec = specOf({ x: 9000, y: -9000, a: 1 }, BOX);

  assert.ok(spec.x <= 1.15 && spec.y >= -0.15);
  assert.equal(spec.a, 1);
});
