import assert from "node:assert/strict";
import { test } from "node:test";

import { railItems } from "./onboarding-rail.ts";
import { flowSteps } from "./onboarding-steps.ts";

const DESKTOP = flowSteps("desktop", true);

const NONE: ReadonlySet<never> = new Set();

function marks(current: Parameters<typeof railItems>[1], skipped: ReadonlySet<never> = NONE) {
  return railItems(DESKTOP, current, skipped).map((item) => `${item.id}:${item.mark}`);
}

test("the rail lists the numbered steps, never welcome or done", () => {
  const ids = railItems(DESKTOP, "look", NONE).map((item) => item.id);

  assert.deepEqual(ids, ["look", "machines", "agents", "project", "notifications"]);
});

test("steps before the current one are done, the current one is here, the rest are next", () => {
  assert.deepEqual(marks("agents"), [
    "look:done",
    "machines:done",
    "agents:here",
    "project:next",
    "notifications:next",
  ]);
});

test("on welcome nothing is done yet", () => {
  assert.ok(marks("welcome").every((mark) => mark.endsWith(":next")));
});

test("on done every step that was not skipped is done", () => {
  assert.ok(marks("done").every((mark) => mark.endsWith(":done")));
});

test("a skipped step keeps its own mark after the flow moves on", () => {
  const items = railItems(DESKTOP, "project", new Set(["machines"] as const));

  assert.equal(items.find((item) => item.id === "machines")?.mark, "skipped");
  assert.equal(items.find((item) => item.id === "look")?.mark, "done");
});

test("the phone flow rail has only the steps that flow has", () => {
  const phone = flowSteps("phone", true);
  const ids = railItems(phone, "look", NONE).map((item) => item.id);

  assert.deepEqual(ids, ["look", "notifications"]);
});
