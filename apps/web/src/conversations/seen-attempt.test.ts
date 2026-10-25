import assert from "node:assert/strict";
import { test } from "node:test";

import { SEEN_DWELL_MS, seenDelay, settleAttempt, startAttempt } from "./seen-attempt.ts";

test("new output waits the dwell before it is marked seen", () => {
  assert.equal(seenDelay(null, 12), SEEN_DWELL_MS);
  assert.equal(seenDelay(settleAttempt(startAttempt(null, 9), 9, true), 12), SEEN_DWELL_MS);
});

test("a pending or saved seen mark is not sent again for the same output", () => {
  const pending = startAttempt(null, 12);

  assert.equal(seenDelay(pending, 12), null);
  assert.equal(seenDelay(settleAttempt(pending, 12, true), 12), null);
});

test("a failed seen mark is retried with backoff so a read chat doesn't stay unread", () => {
  const failed = settleAttempt(startAttempt(null, 12), 12, false);
  const failedTwice = settleAttempt(startAttempt(failed, 12), 12, false);

  assert.equal(failed?.status, "failed");
  assert.equal(seenDelay(failed, 12), 2_000);
  assert.equal(seenDelay(failedTwice, 12), 4_000);
});

test("a late answer for older output leaves the newer attempt alone", () => {
  const newer = startAttempt(null, 13);

  assert.equal(settleAttempt(newer, 12, false), newer);
});
