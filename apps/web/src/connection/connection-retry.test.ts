import assert from "node:assert/strict";
import { test } from "node:test";

import { retryCountdownText } from "./connection-retry.ts";

test("says nothing without a retry time", () => {
  assert.equal(retryCountdownText(null, 1_000), null);
});

test("counts whole seconds up, so it never shows zero while waiting", () => {
  assert.equal(retryCountdownText(4_000, 1_000), "Reconnecting in 3s.");
  assert.equal(retryCountdownText(4_000, 3_100), "Reconnecting in 1s.");
});

test("drops the countdown once the retry time has passed", () => {
  assert.equal(retryCountdownText(4_000, 4_000), "Reconnecting.");
  assert.equal(retryCountdownText(4_000, 9_000), "Reconnecting.");
});
