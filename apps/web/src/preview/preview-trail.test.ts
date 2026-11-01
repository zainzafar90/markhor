import assert from "node:assert/strict";
import { test } from "node:test";

import { EMPTY_TRAIL, stepTrail, visitStop } from "./preview-trail.ts";

const HOME = { port: 5173, path: "/" };
const ABOUT = { port: 5173, path: "/about" };
const NEXT = { port: 3000, path: "/" };

test("an empty trail goes nowhere", () => {
  assert.equal(stepTrail(EMPTY_TRAIL, -1), null);
  assert.equal(stepTrail(EMPTY_TRAIL, 1), null);
});

test("back and forward walk the stops and stop at the ends", () => {
  const trail = visitStop(visitStop(EMPTY_TRAIL, HOME), ABOUT);
  const back = stepTrail(trail, -1);

  assert.deepEqual(back?.stops[back.at], HOME);
  assert.equal(stepTrail(back ?? trail, -1), null);
  assert.equal(stepTrail(trail, 1), null);
});

test("a new stop after going back drops what was ahead", () => {
  const trail = visitStop(visitStop(EMPTY_TRAIL, HOME), ABOUT);
  const branched = visitStop(stepTrail(trail, -1) ?? trail, NEXT);

  assert.deepEqual(branched.stops, [HOME, NEXT]);
});

test("the same stop twice is one stop", () => {
  const trail = visitStop(visitStop(EMPTY_TRAIL, HOME), HOME);

  assert.equal(trail.stops.length, 1);
});
