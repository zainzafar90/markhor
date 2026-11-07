import assert from "node:assert/strict";
import { test } from "node:test";

import { foldProgress } from "../../transcript/tool/live-output.ts";
import { isLiveStep, liveSteps } from "./mock-live-script.ts";

test("/live streams 30 lines with a progress bar, then completes", () => {
  const steps = liveSteps("run /live");
  const frames = steps.filter(isLiveStep);
  const shown = frames.reduce((text, step) => foldProgress(text, step.live.text), "");

  assert.equal(frames.length, 30);
  assert.equal(shown.split("\n").length - 1, 30 - 10 + 1);
  assert.ok(!shown.includes("\r"));
  assert.ok(shown.includes("Downloading 100%"));
  assert.ok(!shown.includes("Downloading 90%"));
  assert.deepEqual(
    steps.flatMap((step) => (isLiveStep(step) ? [] : [step.type])),
    ["run.tool_call", "run.tool_result"],
  );
  assert.deepEqual(liveSteps("hello"), []);
});
