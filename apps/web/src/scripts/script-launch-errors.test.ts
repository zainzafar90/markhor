import assert from "node:assert/strict";
import { test } from "node:test";

import { launchError, setLaunchError } from "./script-launch-errors.ts";

test("old launch errors are evicted instead of accumulating for the session", () => {
  for (let at = 0; at < 101; at += 1) {
    setLaunchError(`chat-${at}`, "failed");
  }

  assert.equal(launchError("chat-0"), null);
  assert.equal(launchError("chat-100"), "failed");
});
