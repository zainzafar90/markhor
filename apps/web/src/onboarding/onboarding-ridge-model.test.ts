import assert from "node:assert/strict";
import { test } from "node:test";

import { RIDGE_CREST, RIDGE_SUMMIT_X } from "./onboarding-ridge-crest.ts";
import { easeInOut, ledgesFor, ridgeY } from "./onboarding-ridge-model.ts";

const ALL_STEPS = ["welcome", "look", "agents", "project", "done"] as const;

test("the crest height interpolates between rendered points", () => {
  const [first = 0, second = 0] = RIDGE_CREST;

  assert.equal(ridgeY(0), first);
  assert.equal(ridgeY(5), (first + second) / 2);
});

test("every setup starts low and ends on the summit", () => {
  assert.equal(ledgesFor(ALL_STEPS).at(-1), RIDGE_SUMMIT_X);
  assert.equal(ledgesFor(["welcome", "look", "done"]).at(-1), RIDGE_SUMMIT_X);
  assert.equal(ledgesFor(ALL_STEPS)[0], ledgesFor(["welcome", "look", "done"])[0]);
});

test("each ledge sits higher than the last", () => {
  const heights = ledgesFor(ALL_STEPS).map(ridgeY);

  assert.deepEqual(
    heights,
    [...heights].sort((a, b) => b - a),
  );
});

test("the climb eases from rest to rest", () => {
  assert.equal(easeInOut(0), 0);
  assert.equal(easeInOut(0.5), 0.5);
  assert.equal(easeInOut(1), 1);
});
