// Two tabs (two stores over one origin's storage) retry the same command
// concurrently. Replies are released by hand so each interleaving is
// explicit. One tab's definite refusal must never erase the other tab's
// attempt, which may have been stored.

import assert from "node:assert/strict";
import { test } from "node:test";
import { createIntakeClient } from "../src/intake/intake-api.ts";
import { createPendingStore } from "../src/intake/pending-store.ts";
import { recordIntent, send } from "../src/intake/submission.ts";
import { TARGET, TOKEN, acceptedRecord, bindingFor, memoryStorage } from "./helpers/fakes.mjs";

/** Every request waits until the test resolves or rejects it. */
function gatedFetch() {
  const pending = [];
  const fetch = (_url, init) =>
    new Promise((resolve, reject) => pending.push({ resolve, reject, init }));
  return { fetch, pending };
}
const refusal = () =>
  new Response(JSON.stringify({ error: "invalid_request", message: "bad", acknowledged: false }), {
    status: 400,
    headers: { "content-type": "application/json" },
  });

async function twoTabs() {
  const backing = new Map();
  const tabA = createPendingStore(memoryStorage(backing));
  const tabB = createPendingStore(memoryStorage(backing));
  const record = await recordIntent(tabA, bindingFor(TARGET), "shared");
  const staleB = tabB.get(TARGET.key, record.commandId); // B's view before either retries
  const net = gatedFetch();
  const client = createIntakeClient({ target: TARGET, token: TOKEN, fetch: net.fetch });
  const deps = (store) => ({ store, client, environmentId: "env-a" });
  return { tabA, tabB, record, staleB, net, deps, backing };
}

test("A's lost reply survives B's later refusal when A started first", async () => {
  const { tabA, tabB, record, staleB, net, deps } = await twoTabs();
  const sendA = send(deps(tabA), record);
  const sendB = send(deps(tabB), staleB);
  assert.equal(net.pending.length, 2, "both attempts are in flight");

  net.pending[1].resolve(refusal()); // B: a definite refusal of B's attempt only
  assert.equal((await sendB).state, "unconfirmed");
  net.pending[0].reject(new TypeError("Failed to fetch")); // A: may have committed
  await sendA;

  const final = tabA.get(TARGET.key, record.commandId);
  assert.equal(final.state, "unconfirmed");
  assert.equal(final.attempts.length, 2);
  assert.equal(final.definiteAttempts.length, 1, "A's attempt is still possibly stored");
});

test("a stale tab's early refusal cannot settle an attempt another tab started", async () => {
  const { tabA, tabB, record, staleB, net, deps } = await twoTabs();
  const sendB = send(deps(tabB), staleB); // B starts first, from its stale copy
  const sendA = send(deps(tabA), record);
  net.pending[0].resolve(refusal()); // B's own view says "every attempt refused"
  await sendB;
  assert.equal(
    tabB.get(TARGET.key, record.commandId).state,
    "unconfirmed",
    "the merge sees A's attempt",
  );
  net.pending[1].reject(new TypeError("Failed to fetch"));
  await sendA;
  assert.equal(tabA.get(TARGET.key, record.commandId).state, "unconfirmed");
});

test("a lost overlapping write never makes the command discardable", async () => {
  const { tabA, tabB, record, staleB, net, deps, backing } = await twoTabs();
  const key = [...backing.keys()].find((k) => k.endsWith(record.commandId));
  const sendA = send(deps(tabA), record); // A records its attempt and POSTs
  // B read before A's write and writes after it: localStorage is not atomic
  // across tabs, so A's attempt ID vanishes from storage.
  const bView = JSON.parse(backing.get(key));
  backing.set(key, JSON.stringify({ ...bView, attempts: ["attempt-from-b"] }));
  const sendB = send(deps(tabB), staleB);
  assert.equal(net.pending.length, 2);
  const stored = JSON.parse(backing.get(key)).attempts;
  assert.equal(stored.length, 2, "only B's two IDs: A's attempt was lost from raw storage");
  assert.ok(stored.includes("attempt-from-b"));

  net.pending[1].resolve(refusal()); // B is refused; it only ever saw its own attempt
  const b = await sendB;
  assert.equal(b.state, "unconfirmed", "a refusal settles nothing");
  assert.equal(tabB.dismiss(b), false, "and the identity cannot be hidden");
  net.pending[0].reject(new TypeError("Failed to fetch")); // A may have committed
  await sendA;
  const final = tabA.get(TARGET.key, record.commandId);
  assert.equal(final.state, "unconfirmed");
  assert.equal(final.commandId, record.commandId);
  assert.equal(final.body, record.body, "frozen intent kept for an explicit check or retry");
});

test("Hide judges the stored record, not the caller's stale copy", async () => {
  const { tabA, record } = await twoTabs();
  const staleAccepted = { ...record, state: "accepted" }; // e.g. an outdated view
  assert.equal(tabA.dismiss(staleAccepted), false, "stored copy is still unconfirmed");
  assert.ok(tabA.get(TARGET.key, record.commandId));
  tabA.save(acceptedRecord(record));
  assert.equal(tabA.dismiss(record), true, "a stored accepted record may be hidden");
  assert.equal(tabA.get(TARGET.key, record.commandId), null);
});
