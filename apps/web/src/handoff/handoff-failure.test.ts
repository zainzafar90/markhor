import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import { switchFailure } from "./handoff-failure.ts";
import { WAIT_FOR_TURN } from "./handoff-pick-reason.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

function rejected(
  error: "switch_stale" | "switch_running" | "unsupported" | "invalid",
  message: string,
) {
  const result: ApiResult<never> = {
    kind: "rejected",
    status: 409,
    error: { environment_id: ENV, error, message },
    retryAfterMs: null,
  };

  return result;
}

test("a stale pick refreshes the chat and asks to pick again", () => {
  const failure = switchFailure(
    rejected("switch_stale", "This chat changed. Pick the agent again."),
  );

  assert.deepEqual(failure, {
    message: "This chat changed. Pick the agent again.",
    refresh: true,
  });
});

test("a pick refused for a running turn shows the server's own words", () => {
  const failure = switchFailure(rejected("switch_running", WAIT_FOR_TURN));

  assert.deepEqual(failure, { message: WAIT_FOR_TURN, refresh: true });
});

test("other refusals and lost connections are reported, not turned into a refresh", () => {
  assert.deepEqual(switchFailure(rejected("unsupported", "pi has no fresh session")), {
    message: "This server can't do that: pi has no fresh session.",
    refresh: false,
  });
  assert.deepEqual(switchFailure({ kind: "unknown", reason: "network error" }), {
    message: "No reply from this server. It may have gone through; check before trying again.",
    refresh: false,
  });
});

test("a refused mode shows the server's words without the invalid code", () => {
  const message = "Pi cannot run in a mode as safe as the one picked; it only has: Full access";

  assert.deepEqual(switchFailure(rejected("invalid", message)), { message, refresh: false });
});
