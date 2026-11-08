import assert from "node:assert/strict";
import { test } from "node:test";

import { recoveryLines } from "./recovery-lines.ts";

test("completed and interrupted recovery show their evidence", () => {
  assert.deepEqual(
    recoveryLines({ outcome: "completed", evidence: "prompt found, finished" }, "completed"),
    [
      "Finished while Markhor was down (recovered from the agent's history)",
      "prompt found, finished",
    ],
  );
  assert.deepEqual(
    recoveryLines({ outcome: "interrupted", evidence: "never finished" }, "interrupted"),
    ["Stopped when Markhor restarted", "never finished"],
  );
});

test("not started keeps its one line and unknown shows none", () => {
  assert.deepEqual(
    recoveryLines({ outcome: "not_started", evidence: "not in history" }, "failed"),
    ["Never reached the agent (checked its history)"],
  );
  assert.deepEqual(
    recoveryLines({ outcome: "unknown", evidence: "server restarted" }, "dispatch_unknown"),
    [],
  );
});

test("a cancelled unknown run keeps its note", () => {
  assert.deepEqual(
    recoveryLines({ outcome: "unknown", evidence: "server restarted" }, "cancelled"),
    ["It may have run before it was cancelled", "server restarted"],
  );
});
