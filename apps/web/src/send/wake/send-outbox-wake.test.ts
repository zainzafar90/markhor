import assert from "node:assert/strict";
import { test } from "node:test";

import {
  accepted,
  CONVERSATION,
  ENVIRONMENT,
  rejected,
  scriptedApi,
  settle,
  UNKNOWN,
} from "../send-test-kit.ts";
import { onlyState, setup } from "../send-outbox-harness.ts";

test("retryNow resends a waiting entry at once with the same id", async () => {
  const api = scriptedApi([() => UNKNOWN, () => UNKNOWN, (body) => accepted(body, true)]);
  const { outbox, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  await clock.advance(1_000);
  assert.equal(api.calls.length, 2);

  outbox.retryNow();
  await settle();

  assert.equal(api.calls.length, 3);
  assert.equal(new Set(api.calls.map((call) => call.command_id)).size, 1);
  assert.equal(onlyState(outbox), "accepted");

  await clock.advance(60_000);
  assert.equal(api.calls.length, 3);
});

test("retryNow cancels the old timer so it does not post twice", async () => {
  const api = scriptedApi([() => UNKNOWN, () => UNKNOWN]);
  const { outbox, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  outbox.retryNow();
  await settle();
  assert.equal(api.calls.length, 2);

  await clock.advance(1_999);
  assert.equal(api.calls.length, 2);
  await clock.advance(1);
  assert.equal(api.calls.length, 3);
});

test("retryNow leaves blocked, rejected and rate-limited sends alone", async () => {
  for (const reply of [
    () => rejected(401, "unauthorized"),
    () => rejected(403, "environment_mismatch"),
    () => rejected(409, "command_id_conflict"),
    () => rejected(429, "rate_limited", 7_000),
  ]) {
    const api = scriptedApi([reply]);
    const { outbox } = setup(api);

    outbox.send(CONVERSATION, "hello", ENVIRONMENT);
    await settle();
    outbox.retryNow();
    await settle();

    assert.equal(api.calls.length, 1);
  }
});
