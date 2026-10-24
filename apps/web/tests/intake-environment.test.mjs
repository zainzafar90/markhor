// Environment binding: an intent frozen for one environment can never be
// stored in, or confirmed by, a different backend at the same origin.

import assert from "node:assert/strict";
import { test } from "node:test";
import { createIntakeClient } from "../src/intake/intake-api.ts";
import { createPendingStore } from "../src/intake/pending-store.ts";
import { check, recordIntent, send } from "../src/intake/submission.ts";
import { TARGET, TOKEN, bindingFor, fakeIntakeServer, memoryStorage } from "./helpers/fakes.mjs";

function setup() {
  const server = fakeIntakeServer({ environmentId: "env-a" });
  const store = createPendingStore(memoryStorage());
  const client = createIntakeClient({ target: TARGET, token: TOKEN, fetch: server.fetch });
  return { server, store, client };
}

test("the frozen body carries the expected environment as a precondition", async () => {
  const { store } = setup();
  const record = await recordIntent(store, bindingFor(TARGET, "env-a"), "bound");
  assert.equal(JSON.parse(record.body).expected_environment_id, "env-a");
  assert.equal(record.environmentId, "env-a");
});

test("after a backend swap the old intent is refused locally once the new environment is known", async () => {
  const { server, store, client } = setup();
  server.next("drop_before");
  const lost = await send(
    { store, client, environmentId: "env-a" },
    await recordIntent(store, bindingFor(TARGET), "old"),
  );
  server.swapEnvironment("env-b");
  await assert.rejects(
    send({ store, client, environmentId: "env-b" }, lost),
    /different server environment/,
  );
  assert.equal(server.posts().length, 1, "no request was made to the new environment");
});

test("if the swap races the retry, the server refuses before storing anything", async () => {
  const { server, store, client } = setup();
  server.next("drop_before");
  const deps = { store, client, environmentId: "env-a" }; // client still believes env-a
  const lost = await send(deps, await recordIntent(store, bindingFor(TARGET), "old"));
  server.swapEnvironment("env-b");
  const after = await send(deps, lost);
  assert.equal(after.state, "unconfirmed", "it may still be in env-a");
  assert.match(after.problem, /Not sent here/);
  assert.equal(server.state.commands.size, 0, "env-b stored nothing");
});

test("a receipt from another environment never confirms the intent", async () => {
  const { server, store, client } = setup();
  const deps = { store, client, environmentId: "env-a" };
  server.next("drop_before");
  const lost = await send(deps, await recordIntent(store, bindingFor(TARGET), "same words"));
  server.swapEnvironment("env-b");
  server.plant(lost.commandId, "same words"); // identical ID and text, other environment
  const checked = await check(deps, lost);
  assert.equal(checked.state, "unconfirmed");
  assert.match(checked.problem, /different server environment/);
});
