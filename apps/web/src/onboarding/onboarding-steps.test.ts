import assert from "node:assert/strict";
import { test } from "node:test";

import { nextStep, previousStep, stepNumber, stepsFor } from "./onboarding-steps.ts";

test("setup walks forward and back through its steps", () => {
  const steps = stepsFor("desktop");

  assert.equal(nextStep(steps, "welcome"), "look");
  assert.equal(nextStep(steps, "project"), "done");
  assert.equal(nextStep(steps, "done"), "done");
  assert.equal(previousStep(steps, "agents"), "look");
  assert.equal(previousStep(steps, "welcome"), "welcome");
});

test("only the middle steps are numbered, and a phone skips the server ones", () => {
  assert.deepEqual(stepNumber(stepsFor("desktop"), "project"), { at: 3, total: 3 });
  assert.deepEqual(stepNumber(stepsFor("phone"), "look"), { at: 1, total: 1 });
  assert.equal(nextStep(stepsFor("phone"), "look"), "done");
});
