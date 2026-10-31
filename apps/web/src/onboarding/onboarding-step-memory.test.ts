import assert from "node:assert/strict";
import { test } from "node:test";

import { parseStep } from "./onboarding-step-memory.ts";

test("a saved step comes back; anything else starts at the welcome", () => {
  assert.equal(parseStep("agents"), "agents");
  assert.equal(parseStep("nonsense"), "welcome");
  assert.equal(parseStep(null), "welcome");
});
