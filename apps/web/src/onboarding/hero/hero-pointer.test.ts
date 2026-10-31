import assert from "node:assert/strict";
import { test } from "node:test";

import { follow, glareAt } from "./hero-pointer.ts";

test("a glare sweeps now and then, and rests between sweeps", () => {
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

test("the light chases the pointer and fades once it leaves", () => {
  const start = { x: 0, y: 0, a: 1 };
  const chased = follow(start, { x: 100, y: 0 }, true, 0.1);
  const gone = follow(start, { x: 0, y: 0 }, false, 1);

  assert.ok(chased.x > 0 && chased.x < 100);
  assert.ok(gone.a < 0.1);
});
