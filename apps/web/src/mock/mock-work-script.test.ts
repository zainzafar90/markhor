import assert from "node:assert/strict";
import { test } from "node:test";

import { workSteps } from "./mock-work-script.ts";

test("work script keeps each tool running across several steps", () => {
  const steps = workSteps("r1");
  const call = steps.findIndex((step) => step.type === "run.tool_call");
  const result = steps.findIndex((step) => step.type === "run.tool_result");

  assert.ok(call >= 0);
  assert.ok(result - call > 10, "the line needs time to show the tool");
});

test("work script thinks in headed paragraphs the line can pick up", () => {
  const thinking = workSteps("r1")
    .flatMap((step) => (step.type === "run.reasoning" ? [step.data.text] : []))
    .join("");

  assert.match(thinking, /\*\*[^*]+\*\*\n\n/);
});
