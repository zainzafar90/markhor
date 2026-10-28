import assert from "node:assert/strict";
import { test } from "node:test";

import { gateDecision } from "./onboarding-gate.ts";

test("a slow peer offers setup without blocking a fresh current server", () => {
  assert.deepEqual(
    gateDecision({
      record: { kind: "none" },
      chats: { current: "ready", settled: false, anyChats: false },
    }),
    { kind: "offer-resume", step: "welcome" },
  );
});
