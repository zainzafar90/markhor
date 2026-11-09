import assert from "node:assert/strict";
import { test } from "node:test";

import { readRunBasicEvent } from "../../contract/run/run-basic-event-contract.ts";

const BASE = { native_session_id: "s1", model: "m" };

test("a run.started from an older server reads without an agent", () => {
  const event = readRunBasicEvent("run.started", BASE, "event.data");

  assert.deepEqual(event, { type: "run.started", data: BASE });
});

test("a run.started carries the harness and the ACP agent", () => {
  const event = readRunBasicEvent(
    "run.started",
    { ...BASE, harness: "acp", acp_agent: "hermes" },
    "event.data",
  );

  assert.deepEqual(event, {
    type: "run.started",
    data: { ...BASE, harness: "acp", acp_agent: "hermes" },
  });
});

test("an unknown harness on run.started is refused", () => {
  assert.throws(() => readRunBasicEvent("run.started", { ...BASE, harness: "nope" }, "event.data"));
});
