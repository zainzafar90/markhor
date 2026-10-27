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
} from "./send-test-kit.ts";
import { onlyState, setup } from "./send-outbox-harness.ts";

test("record is saved before the first POST and deleted once accepted", async () => {
  const api = scriptedApi([(body) => accepted(body, false)]);
  const { outbox, storage } = setup(api);
  let storedAtPost = 0;
  const original = api.submitCommand;

  api.submitCommand = (conversationId, body) => {
    storedAtPost = storage.items.size;
    return original(conversationId, body);
  };

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();

  assert.equal(storedAtPost, 1);
  assert.equal(storage.items.size, 0);
  assert.equal(onlyState(outbox), "accepted");
});

test("unknown reply retries the same id with 1/2/4 s backoff, then a replay is accepted", async () => {
  const api = scriptedApi([
    () => UNKNOWN,
    () => UNKNOWN,
    () => rejected(503, "persistence_failed"),
    (body) => accepted(body, true),
  ]);
  const { outbox, storage, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  assert.equal(onlyState(outbox), "unconfirmed");

  await clock.advance(999);
  assert.equal(api.calls.length, 1);
  await clock.advance(1);
  assert.equal(api.calls.length, 2);
  await clock.advance(2_000);
  assert.equal(api.calls.length, 3);
  await clock.advance(4_000);
  assert.equal(api.calls.length, 4);

  assert.equal(new Set(api.calls.map((call) => JSON.stringify(call))).size, 1);
  assert.equal(onlyState(outbox), "accepted");
  assert.equal(storage.items.size, 0);
});

test("command_id_conflict is shown as an error and the id is never reused", async () => {
  const api = scriptedApi([() => rejected(409, "command_id_conflict")]);
  const { outbox, storage, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  await clock.advance(60_000);

  assert.equal(onlyState(outbox), "rejected");
  assert.equal(api.calls.length, 1);
  assert.equal(storage.items.size, 0);
});

test("401 stops, asks for the token, keeps the record and resumes with the same id", async () => {
  const api = scriptedApi([() => rejected(401, "unauthorized"), (body) => accepted(body, false)]);
  const { outbox, storage, clock, unauthorized } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  await clock.advance(60_000);

  assert.equal(onlyState(outbox), "blocked");
  assert.equal(unauthorized(), 1);
  assert.equal(api.calls.length, 1);
  assert.equal(storage.items.size, 1);

  outbox.resumeUnauthorized();
  await settle();
  assert.equal(api.calls[1]?.command_id, api.calls[0]?.command_id);
  assert.equal(onlyState(outbox), "accepted");
});

test("404 stops, drops the record and reloads conversations", async () => {
  const api = scriptedApi([() => rejected(404, "not_found")]);
  const { outbox, storage, refreshes, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  await clock.advance(60_000);

  assert.equal(onlyState(outbox), "rejected");
  assert.deepEqual(refreshes, ["conversations"]);
  assert.equal(storage.items.size, 0);
  assert.equal(api.calls.length, 1);
});

test("429 retries the same id after Retry-After", async () => {
  const api = scriptedApi([
    () => rejected(429, "rate_limited", 7_000),
    (body) => accepted(body, false),
  ]);
  const { outbox, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();

  const entry = outbox.entries()[0];
  assert.ok(
    entry?.kind === "pending" && entry.state.kind === "unconfirmed" && entry.state.rateLimited,
  );
  await clock.advance(6_999);
  assert.equal(api.calls.length, 1);
  await clock.advance(1);
  assert.equal(api.calls[1]?.command_id, api.calls[0]?.command_id);
  assert.equal(onlyState(outbox), "accepted");
});

test("backoff caps at 30 s", async () => {
  const api = scriptedApi([]);
  const { outbox, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();

  for (const delay of [1_000, 2_000, 4_000, 8_000, 16_000, 30_000, 30_000]) {
    const before = api.calls.length;
    await clock.advance(delay);
    assert.equal(api.calls.length, before + 1, `after ${delay} ms`);
  }
});

test("an offline peer behind the hub keeps the send waiting on the same id", async () => {
  const api = scriptedApi([
    () => rejected(503, "peer_unreachable"),
    () => rejected(504, "peer_no_reply"),
    (body) => accepted(body, true),
  ]);
  const { outbox, storage, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  assert.equal(onlyState(outbox), "unconfirmed");
  assert.equal(storage.items.size, 1);

  await clock.advance(1_000);
  await clock.advance(2_000);

  assert.equal(api.calls.length, 3);
  assert.equal(new Set(api.calls.map((call) => JSON.stringify(call))).size, 1);
  assert.equal(onlyState(outbox), "accepted");
});

test("a caller-chosen id still in flight is not posted a second time", async () => {
  const api = scriptedApi([() => UNKNOWN, (body) => accepted(body, true)]);
  const { outbox } = setup(api);
  const id = "01920000-0000-7000-8000-0000000000aa";

  outbox.send(CONVERSATION, "hello", ENVIRONMENT, null, undefined, id);
  await settle();
  outbox.send(CONVERSATION, "hello", ENVIRONMENT, null, undefined, id);
  await settle();

  assert.equal(api.calls.length, 1);
  assert.equal(api.calls[0]?.command_id, id);
});
