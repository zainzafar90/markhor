import assert from "node:assert/strict";
import { test } from "node:test";

import { easeInOut, ledgesFor, ridgeY } from "./onboarding-ridge-model.ts";

test("the ridge height follows its points and interpolates between them", () => {
  assert.equal(ridgeY(0), 178);
  assert.equal(ridgeY(1180), 14);
  assert.equal(ridgeY(48), 172);
});

test("every setup starts low and ends on the summit", () => {
  assert.deepEqual(
    ledgesFor(["welcome", "look", "agents", "project", "done"]),
    [210, 420, 640, 860, 1180],
  );
  assert.deepEqual(ledgesFor(["welcome", "look", "done"]), [210, 640, 1180]);
});

test("the summit is the highest point on the climb", () => {
  const heights = ledgesFor(["welcome", "look", "agents", "project", "done"]).map(ridgeY);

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
