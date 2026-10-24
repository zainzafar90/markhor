// Send/retry/check behavior against a stateful model of the intake server.
// Each test drives the real modules end to end: durable record, HTTP request
// bytes, receipt verification and the resulting stored state.

import assert from "node:assert/strict";
import { test } from "node:test";
import { createIntakeClient } from "../src/intake/intake-api.ts";
import { createPendingStore } from "../src/intake/pending-store.ts";
import { check, recordIntent, send } from "../src/intake/submission.ts";
import { TARGET, TOKEN, bindingFor, fakeIntakeServer, memoryStorage } from "./helpers/fakes.mjs";

function setup({ timeoutMs = 50, backing = new Map(), server = fakeIntakeServer() } = {}) {
  const store = createPendingStore(memoryStorage(backing));
  const client = createIntakeClient({
    target: TARGET,
    token: TOKEN,
    fetch: server.fetch,
    timeoutMs,
  });
  const deps = { store, client, environmentId: "env-a" };
  return { server, store, deps, backing, binding: bindingFor(TARGET) };
}

test("a reply lost after commit, then retry, replays the frozen body under the same ID", async () => {
  const { server, store, deps, binding } = setup();
  const record = await recordIntent(store, binding, "run the tests");
  server.next("lose_reply");
  const afterLoss = await send(deps, record);
  assert.equal(afterLoss.state, "unconfirmed");
  assert.match(afterLoss.problem, /may or may not have been stored/);

  const resolved = await send(deps, afterLoss);
  assert.equal(resolved.state, "accepted");
  const [first, second] = server.posts();
  assert.equal(first.body, second.body, "same bytes on every attempt");
  assert.equal(JSON.parse(second.body).command_id, record.commandId);
  assert.equal(first.authorization, `Bearer ${TOKEN}`);
  assert.equal(first.credentials, "omit");
  assert.equal(server.state.commands.size, 1, "one stored command despite two sends");
});

test("a timeout after commit is unknown; checking then confirms the stored receipt", async () => {
  const { server, store, deps, binding } = setup({ timeoutMs: 20 });
  server.next("hang");
  const after = await send(deps, await recordIntent(store, binding, "slow server"));
  assert.equal(after.state, "unconfirmed");
  assert.match(after.problem, /No reply within/);
  const checked = await check(deps, after);
  assert.equal(checked.state, "accepted");
  assert.equal(server.posts().length, 1, "checking never resends");
});

test("nothing is sent unless the intention and the attempt are durably recorded", async () => {
  const { server, deps, binding } = setup();
  const broken = createPendingStore(memoryStorage(new Map(), { failWrites: true }));
  await assert.rejects(recordIntent(broken, binding, "never sent"), /storage is full/);

  const options = { failWrites: false };
  const store = createPendingStore(memoryStorage(new Map(), options));
  const record = await recordIntent(store, binding, "recorded, then storage fills up");
  options.failWrites = true;
  await assert.rejects(send({ ...deps, store }, record), /storage is full/);
  assert.equal(server.state.requests.length, 0);
});

test("a GET 404 is not proof: the command stays unconfirmed and retry can still store it", async () => {
  const { server, store, deps, binding } = setup();
  server.next("drop_before");
  const lost = await send(deps, await recordIntent(store, binding, "maybe stored"));
  const missed = await check(deps, lost);
  assert.equal(missed.state, "unconfirmed");
  assert.match(missed.problem, /could still arrive/);
  const stored = await send(deps, missed);
  assert.equal(stored.state, "accepted");
});

test("a 502 after commit stays uncertain, and a later 400 keeps it unconfirmed", async () => {
  const { server, store, deps, binding } = setup();
  server.next("gateway_502");
  const afterGateway = await send(deps, await recordIntent(store, binding, "behind a proxy"));
  assert.equal(afterGateway.state, "unconfirmed");
  assert.doesNotMatch(afterGateway.problem, /not stored/i);
  server.next({ status: 400, code: "invalid_request" });
  const afterRejection = await send(deps, afterGateway);
  assert.equal(afterRejection.state, "unconfirmed", "the 502 attempt may have committed");
  assert.equal(server.state.commands.size, 1, "and in fact it had");
});

test("a refusal never makes the command discardable, even on its first attempt", async () => {
  const { server, store, deps, binding } = setup();
  server.next({ status: 422, code: "unsupported_command" });
  const after = await send(deps, await recordIntent(store, binding, "a"));
  assert.equal(after.state, "unconfirmed");
  assert.match(after.problem, /Refused \(422\).*stays unconfirmed/);
  assert.equal(store.dismiss(after), false);
  assert.equal(store.list(TARGET.key).length, 1, "the identity is kept");
});

test("same-ID conflict keeps the original text and never resends under a new ID", async () => {
  const { server, store, deps, binding } = setup();
  const record = await recordIntent(store, binding, "original");
  server.plant(record.commandId, "someone else's words");
  const after = await send(deps, record);
  assert.equal(after.state, "conflict");
  assert.equal(after.text, "original");
  assert.equal(await send(deps, after), after, "a conflicted command is not sent again");
  assert.equal(server.posts().length, 1);
  assert.equal(store.list(TARGET.key).length, 1, "no replacement command was created");
});

test("a GET receipt for a different intent under our ID never marks our text accepted", async () => {
  const { server, store, deps, binding } = setup();
  server.next("drop_before");
  const lost = await send(deps, await recordIntent(store, binding, "mine"));
  server.plant(lost.commandId, "not mine");
  const checked = await check(deps, lost);
  assert.equal(checked.state, "conflict");
  assert.equal(checked.receipt, null);
});

test("a send interrupted by a reload counts as uncertain", async () => {
  const backing = new Map();
  const server = fakeIntakeServer();
  const tab = setup({ backing, server, timeoutMs: 200 });
  const record = await recordIntent(tab.store, tab.binding, "interrupted");
  server.next("hang");
  void send(tab.deps, record); // the tab "dies" with the request in flight

  const reloaded = setup({ backing, server });
  const restored = reloaded.store.get(TARGET.key, record.commandId);
  assert.equal(restored.attempts.length, 1, "the attempt was recorded before it left");
  assert.equal(restored.definiteAttempts.length, 0, "and it has no definite reply");
  server.next({ status: 400, code: "invalid_request" });
  const after = await send(reloaded.deps, restored);
  assert.equal(after.state, "unconfirmed", "the cut-off attempt could have committed");
});
