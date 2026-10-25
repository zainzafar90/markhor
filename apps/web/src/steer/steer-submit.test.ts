import assert from "node:assert/strict";
import { test } from "node:test";

import {
  accepted,
  CONVERSATION,
  ENVIRONMENT,
  manualClock,
  rejected,
  scriptedApi,
  settle,
  UNKNOWN,
} from "../send/send-test-kit.ts";
import { steerCommand, submitSteer, type SteerOutcome } from "./steer-submit.ts";

const command = steerCommand({
  commandId: "01920000-0000-7000-8000-00000000a003",
  text: "use staging",
  model: null,
  runId: "01920000-0000-7000-8000-00000000f001",
  environmentId: ENVIRONMENT,
});

async function run(api: ReturnType<typeof scriptedApi>, ms = 0): Promise<SteerOutcome> {
  const clock = manualClock();
  const pending = submitSteer(
    { api, clock, onUnauthorized: () => undefined },
    CONVERSATION,
    command,
  );

  for (let step = 0; step < 8; step += 1) {
    await settle();
    await clock.advance(ms);
  }

  return pending;
}

test("a steer is its own command bound to the running run, text only", () => {
  assert.equal(command.kind, "steer");
  assert.equal(command.expected_run_id, "01920000-0000-7000-8000-00000000f001");
  assert.equal(command.attachments, undefined);
});

test("a stored steer settles once with the first receipt", async () => {
  const api = scriptedApi([(body) => accepted(body, false)]);

  assert.deepEqual(await run(api), { kind: "stored" });
  assert.equal(api.calls.length, 1);
});

test("an unknown outcome retries the same command id until the replay lands", async () => {
  const api = scriptedApi([
    () => UNKNOWN,
    () => rejected(503, "persistence_failed"),
    (body) => accepted(body, true),
  ]);

  assert.deepEqual(await run(api, 30_000), { kind: "stored" });
  assert.equal(new Set(api.calls.map((call) => JSON.stringify(call))).size, 1);
});

test("a turn that ended first is a mismatch, never a queued message or an interrupt", async () => {
  const api = scriptedApi([() => rejected(409, "run_mismatch")]);
  const outcome = await run(api);

  assert.equal(outcome.kind, "mismatch");
  assert.deepEqual(
    api.calls.map((call) => call.kind),
    ["steer"],
  );
});

test("an agent that cannot take it now is refused with the reason, nothing retried", async () => {
  const api = scriptedApi([() => rejected(422, "unsupported")]);
  const outcome = await run(api);

  assert.equal(outcome.kind, "refused");
  assert.equal(api.calls.length, 1);
});

test("retries stop after the limit and say the outcome is unconfirmed", async () => {
  const api = scriptedApi([]);
  const outcome = await run(api, 30_000);

  assert.equal(outcome.kind, "unconfirmed");
  assert.equal(api.calls.length, 4);
});
