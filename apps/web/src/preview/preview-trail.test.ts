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

test("pages the frame reaches by itself join the trail and back returns to the opened page", () => {
  const opened = visitStop(EMPTY_TRAIL, HOME);
  const clicked = visitStop(opened, ABOUT);
  const back = stepTrail(clicked, -1);

  assert.deepEqual(clicked.stops, [HOME, ABOUT]);
  assert.deepEqual(back?.stops[back.at], HOME);
});

test("the load that follows a back step reports the current stop and changes nothing", () => {
  const trail = stepTrail(visitStop(visitStop(EMPTY_TRAIL, HOME), ABOUT), -1) ?? EMPTY_TRAIL;

  assert.equal(visitStop(trail, HOME), trail);
});
