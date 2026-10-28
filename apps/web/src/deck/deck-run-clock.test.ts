import assert from "node:assert/strict";
import { test } from "node:test";

import { formatRunClock } from "./deck-run-clock.ts";

test("run clock reads mm:ss, then h:mm:ss", () => {
  assert.equal(formatRunClock(724_000), "12:04");
  assert.equal(formatRunClock(5_000), "00:05");
  assert.equal(formatRunClock(3_725_000), "1:02:05");
  assert.equal(formatRunClock(-1), "00:00");
});
