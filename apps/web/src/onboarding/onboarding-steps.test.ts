import assert from "node:assert/strict";
import { test } from "node:test";

import {
  flowSteps,
  positionOf,
  resolveStep,
  stepAfter,
  stepAnnouncement,
  stepBefore,
} from "./onboarding-steps.ts";

test("the desktop flow without notifications counts four steps between welcome and done", () => {
  const steps = flowSteps("desktop", false);

  assert.deepEqual(steps, ["welcome", "look", "machines", "agents", "project", "done"]);
  assert.deepEqual(positionOf(steps, "look"), { number: 1, total: 4 });
  assert.deepEqual(positionOf(steps, "project"), { number: 4, total: 4 });
});

test("the desktop flow adds notifications before done only when the browser can show them", () => {
  const steps = flowSteps("desktop", true);

  assert.deepEqual(steps.slice(-2), ["notifications", "done"]);
  assert.deepEqual(positionOf(steps, "notifications"), { number: 5, total: 5 });
});

test("the phone flow is welcome, look, notifications and done, with machines left out", () => {
  const steps = flowSteps("phone", true);

  assert.deepEqual(steps, ["welcome", "look", "notifications", "done"]);
  assert.deepEqual(positionOf(steps, "notifications"), { number: 2, total: 2 });
});

test("welcome and done show no progress, so they are not counted", () => {
  const steps = flowSteps("desktop", false);

  assert.equal(positionOf(steps, "welcome"), null);
  assert.equal(positionOf(steps, "done"), null);
});

test("back from welcome and next from done go nowhere, so the ends cannot be passed", () => {
  const steps = flowSteps("desktop", false);

  assert.equal(stepBefore(steps, "welcome"), null);
  assert.equal(stepAfter(steps, "done"), null);
  assert.equal(stepAfter(steps, "welcome"), "look");
  assert.equal(stepBefore(steps, "agents"), "machines");
});

test("a saved step the phone flow lacks moves on to the next step it has, never back to welcome", () => {
  const steps = flowSteps("phone", true);

  assert.equal(resolveStep(steps, "agents"), "notifications");
  assert.equal(resolveStep(steps, "look"), "look");
});

test("a saved notifications step on a browser that cannot notify moves on to done", () => {
  assert.equal(resolveStep(flowSteps("desktop", false), "notifications"), "done");
});

test("the live region reads the position and the title, and only the title at the ends", () => {
  const steps = flowSteps("desktop", false);

  assert.equal(stepAnnouncement(steps, "machines"), "Step 2 of 4, Your machines");
  assert.equal(stepAnnouncement(steps, "welcome"), "Your AI coding workspace.");
  assert.equal(stepAnnouncement(steps, "done"), "You're all set");
});
