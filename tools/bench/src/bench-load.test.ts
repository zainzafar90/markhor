import assert from "node:assert/strict";
import { test } from "node:test";

import { loadLines, loadReading, NOISY_LOAD_PER_CORE } from "./bench-load.ts";

test("a machine over the per-core line is flagged noisy, one at it is not", () => {
  assert.equal(loadReading(NOISY_LOAD_PER_CORE * 10, 10).noisy, false);
  assert.equal(loadReading(NOISY_LOAD_PER_CORE * 10 + 0.1, 10).noisy, true);
});

test("a core count of zero or a load that is not finite is flagged, not read as idle", () => {
  assert.equal(loadReading(0.1, 0).noisy, true);
  assert.equal(loadReading(Number.NaN, 8).noisy, true);
});

test("a noisy run says so before the numbers, a quiet one only lists the load", () => {
  const noisy = loadLines(loadReading(9, 8));
  const quiet = loadLines(loadReading(0.4, 8));

  assert.match(noisy.join("\n"), /NOISY RUN/);
  assert.doesNotMatch(quiet.join("\n"), /NOISY/);
  assert.match(quiet.join("\n"), /Load average at start: 0\.40/);
});
