import assert from "node:assert/strict";
import { test } from "node:test";

import { readSubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";
import { createHttpSubagentStopApi } from "./subagent-stop-api.ts";
import { stopStateOf } from "./subagent-stop-state.ts";

test("facts read the task id and the stop flag", () => {
  const facts = readSubagentFacts(
    { status: "running", task_id: "a1", can_stop: true, steps: [] },
    "facts",
  );

  assert.equal(facts.task_id, "a1");
  assert.equal(facts.can_stop, true);
  assert.equal(readSubagentFacts({ status: "running" }, "facts").can_stop, undefined);
});

test("a stop is one POST to the run's sub-agent route", async () => {
  const seen: string[] = [];
  const api = createHttpSubagentStopApi((async (method: string, path: string) => {
    seen.push(`${method} ${path}`);

    return { kind: "ok", status: 202, value: null };
  }) as never);

  await api.stopSubagent("run 1", "a/b");

  assert.deepEqual(seen, ["POST /v1/runs/run%201/subagents/a%2Fb/stop"]);
});

test("a 404 stop means the run ended; other refusals stay failures", () => {
  assert.deepEqual(stopStateOf({ kind: "rejected", status: 404 } as never), { kind: "ended" });
  assert.deepEqual(stopStateOf({ kind: "ok", status: 202, value: null }), { kind: "sent" });
  const busy = { kind: "rejected", status: 429, error: { error: "rate_limited", message: "busy" } };

  assert.equal(stopStateOf(busy as never).kind, "failed");
});
