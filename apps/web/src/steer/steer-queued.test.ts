import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { SteerQueued } from "../contract/run/queue-edit-contract.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import { ENVIRONMENT, manualClock, rejected, settle, UNKNOWN } from "../send/send-test-kit.ts";
import { steerQueued, type QueuedSteerOutcome } from "./steer-queued.ts";

const ROW = "01920000-0000-7000-8000-00000000a009";
const RUN = "01920000-0000-7000-8000-00000000f001";

const OK: ApiResult<OkReply> = { kind: "ok", status: 200, value: { environment_id: ENVIRONMENT } };

function fakeApi(replies: Array<ApiResult<OkReply>>) {
  const calls: Array<{ commandId: string; body: SteerQueued }> = [];

  return {
    calls,
    api: {
      steerQueued: async (commandId: string, body: SteerQueued) => {
        calls.push({ commandId, body: structuredClone(body) });
        return replies[calls.length - 1] ?? UNKNOWN;
      },
    },
  };
}

async function steerRow(fake: ReturnType<typeof fakeApi>): Promise<QueuedSteerOutcome> {
  const clock = manualClock();
  const pending = steerQueued(
    { api: fake.api, clock, onUnauthorized: () => undefined },
    { rowCommandId: ROW, text: "next", runId: RUN },
    ENVIRONMENT,
  );

  for (let step = 0; step < 8; step += 1) {
    await settle();
    await clock.advance(30_000);
  }

  return pending;
}

test("Send now is one call naming the row, its run and its text", async () => {
  const fake = fakeApi([OK]);

  assert.deepEqual(await steerRow(fake), { kind: "steered" });
  assert.deepEqual(fake.calls, [
    {
      commandId: ROW,
      body: { expected_run_id: RUN, expected_environment_id: ENVIRONMENT, text: "next" },
    },
  ]);
});

test("an unknown outcome retries the same body until the replay lands", async () => {
  const fake = fakeApi([UNKNOWN, rejected(503, "persistence_failed"), OK]);

  assert.deepEqual(await steerRow(fake), { kind: "steered" });
  assert.equal(new Set(fake.calls.map((call) => JSON.stringify(call))).size, 1);
});

test("a turn that ended first leaves the row queued and says so", async () => {
  const fake = fakeApi([rejected(409, "run_mismatch")]);
  const outcome = await steerRow(fake);

  assert.equal(outcome.kind, "mismatch");
  assert.match(outcome.kind === "mismatch" ? outcome.message : "", /still queued/);
  assert.equal(fake.calls.length, 1);
});

test("a row the agent cannot take now is refused, nothing retried", async () => {
  const fake = fakeApi([rejected(422, "unsupported")]);

  assert.equal((await steerRow(fake)).kind, "refused");
  assert.equal(fake.calls.length, 1);
});

test("retries stop after the limit and say the outcome is unconfirmed", async () => {
  const fake = fakeApi([]);

  assert.equal((await steerRow(fake)).kind, "unconfirmed");
  assert.equal(fake.calls.length, 4);
});
