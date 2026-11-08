import assert from "node:assert/strict";
import { test } from "node:test";

import { recoveryLines } from "./recovery-lines.ts";

test("completed and interrupted recovery show their evidence", () => {
  assert.deepEqual(recoveryLines({ outcome: "completed", evidence: "prompt found, finished" }), [
    "Finished while Markhor was down (recovered from the agent's history)",
    "prompt found, finished",
  ]);
  assert.deepEqual(recoveryLines({ outcome: "interrupted", evidence: "never finished" }), [
    "Stopped when Markhor restarted",
    "never finished",
  ]);
});

test("not started keeps its one line and unknown shows none", () => {
  assert.deepEqual(recoveryLines({ outcome: "not_started", evidence: "not in history" }), [
    "Never reached the agent (checked its history)",
  ]);
  assert.deepEqual(recoveryLines({ outcome: "unknown", evidence: "server restarted" }), []);
});
