import assert from "node:assert/strict";
import { test } from "node:test";

import { runMode } from "./onboarding-run-mode.ts";

test("moving through a legacy run keeps it unmarked, so a later chat cannot finish it silently", () => {
  assert.deepEqual(runMode({ kind: "running", step: "agents" }), {});
  assert.deepEqual(runMode({ kind: "running", step: "agents", rerun: true }), { rerun: true });
  assert.deepEqual(runMode({ kind: "none" }), { auto: true });
});
