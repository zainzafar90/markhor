import assert from "node:assert/strict";
import { test } from "node:test";

import { clickPoint, revealRadius } from "./theme-reveal.ts";

test("the reveal reaches the furthest corner", () => {
  assert.equal(revealRadius({ x: 0, y: 0 }, 3, 4), 5);
  assert.equal(revealRadius({ x: 3, y: 4 }, 3, 4), 5);
  assert.equal(revealRadius({ x: 1, y: 2 }, 3, 4), Math.hypot(2, 2));
});

test("a pointer click opens from the pointer", () => {
  const element = { getBoundingClientRect: () => ({ left: 0, top: 0, width: 0, height: 0 }) };

  assert.deepEqual(
    clickPoint({ clientX: 40, clientY: 50, currentTarget: element as unknown as Element }),
    { x: 40, y: 50 },
  );
});

test("a keyboard click opens from the control's centre", () => {
  const element = { getBoundingClientRect: () => ({ left: 10, top: 20, width: 100, height: 40 }) };

  assert.deepEqual(
    clickPoint({ clientX: 0, clientY: 0, currentTarget: element as unknown as Element }),
    { x: 60, y: 40 },
  );
});
