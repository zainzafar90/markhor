import assert from "node:assert/strict";
import test from "node:test";

import { sampleEvery, summarize } from "./bench-turns-sample.ts";

test("summarize keeps first, peak and last", () => {
  assert.deepEqual(summarize([5, 9, 7]), { first: 5, peak: 9, last: 7, count: 3 });
  assert.equal(summarize([]), null);
});

test("a failed read is skipped, not fatal", async () => {
  let calls = 0;
  const sampler = sampleEvery(
    "probe",
    async () => {
      calls += 1;

      if (calls === 1) {
        throw new Error("gone");
      }

      return calls;
    },
    5,
  );

  await new Promise((resolve) => setTimeout(resolve, 40));

  const series = await sampler.stop();

  assert.ok(series !== null && series.count >= 2 && series.first === 2);
});
