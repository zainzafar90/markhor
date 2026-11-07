import assert from "node:assert/strict";
import { test } from "node:test";

import { implementStep, turnsPlanOff } from "./plan-implement-model.ts";

test("plan turns off only when this device saw pending become allowed", () => {
  assert.equal(turnsPlanOff("pending", "allowed"), true);
  assert.equal(turnsPlanOff("pending", "denied"), false);
  assert.equal(turnsPlanOff("pending", "expired"), false);
  assert.equal(turnsPlanOff(null, "allowed"), false);
  assert.equal(turnsPlanOff("allowed", "allowed"), false);
});

test("implement sends only after plan off is saved", () => {
  assert.equal(implementStep("off", { kind: "saving", model: "off" }), "wait");
  assert.equal(implementStep("on", { kind: "idle" }), "wait");
  assert.equal(implementStep("off", { kind: "idle" }), "send");
  assert.equal(implementStep("on", { kind: "failed", message: "x" }), "failed");
});
