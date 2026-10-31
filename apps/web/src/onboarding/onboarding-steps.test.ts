import assert from "node:assert/strict";
import { test } from "node:test";

import { nextStep, previousStep, stepsFor } from "./onboarding-steps.ts";

test("setup walks forward and back through its steps", () => {
  const steps = stepsFor("desktop");

  assert.equal(nextStep(steps, "welcome"), "look");
  assert.equal(nextStep(steps, "project"), "done");
  assert.equal(nextStep(steps, "done"), "done");
  assert.equal(nextStep(steps, "look"), "machines");
  assert.equal(previousStep(steps, "agents"), "machines");
  assert.equal(previousStep(steps, "welcome"), "welcome");
});

test("a phone skips the server steps", () => {
  assert.equal(nextStep(stepsFor("phone"), "look"), "done");
});
