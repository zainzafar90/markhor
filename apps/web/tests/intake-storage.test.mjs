// Durable pending records and drafts: reload restore, tab independence,
// target separation, bounded retention, unreadable-record reporting, stale
// async results, and "nothing is sent on load".

import assert from "node:assert/strict";
import { test } from "node:test";
import { loadDraft, saveDraft } from "../src/intake/drafts.ts";
import { createIntakeClient } from "../src/intake/intake-api.ts";
import { RETAINED_SETTLED, createPendingStore } from "../src/intake/pending-store.ts";
import { takeSnapshot, visibleFor } from "../src/intake/record-snapshot.ts";
import { freezeIntent, recordIntent, send } from "../src/intake/submission.ts";
import {
  OTHER_TARGET,
  TARGET,
  TOKEN,
  acceptedRecord,
  bindingFor,
  fakeIntakeServer,
  memoryStorage,
} from "./helpers/fakes.mjs";

const A = bindingFor(TARGET);

test("a reload restores unconfirmed commands with their original ID, body and binding", async () => {
  const backing = new Map();
  const record = await recordIntent(
    createPendingStore(memoryStorage(backing)),
    A,
    "survive reload",
  );
  const restored = createPendingStore(memoryStorage(backing)).list(TARGET.key); // fresh page
  assert.equal(restored.length, 1);
  assert.equal(restored[0].commandId, record.commandId);
  assert.equal(restored[0].body, record.body);
  assert.equal(restored[0].environmentId, "env-a");
  assert.equal(restored[0].state, "unconfirmed");
});

test("two tabs sending at once keep distinct identities and never overwrite each other", async () => {
  const backing = new Map(); // one origin, two tabs
  const tabA = createPendingStore(memoryStorage(backing));
  const tabB = createPendingStore(memoryStorage(backing));
  const [a, b] = await Promise.all([
    recordIntent(tabA, A, "same words"),
    recordIntent(tabB, A, "same words"),
  ]);
  assert.notEqual(a.commandId, b.commandId, "same text from two tabs is two intentions");
  assert.deepEqual(
    tabA
      .list(TARGET.key)
      .map((r) => r.commandId)
      .toSorted(),
    [a.commandId, b.commandId].toSorted(),
  );
});

test("a stale tab cannot downgrade an accepted command back to unconfirmed", async () => {
  const backing = new Map();
  const tabA = createPendingStore(memoryStorage(backing));
  const record = await recordIntent(tabA, A, "accepted elsewhere");
  const staleCopy = tabA.get(TARGET.key, record.commandId);
  const server = fakeIntakeServer();
  const client = createIntakeClient({ target: TARGET, token: TOKEN, fetch: server.fetch });
  await send(
    { store: createPendingStore(memoryStorage(backing)), client, environmentId: "env-a" },
    staleCopy,
  );

  tabA.save({ ...staleCopy, problem: "old view" }); // tab A writes its stale copy
  assert.equal(tabA.get(TARGET.key, record.commandId).state, "accepted");
});

test("records are scoped to their target and cannot be sent to another", async () => {
  const store = createPendingStore(memoryStorage());
  const record = await recordIntent(store, A, "for the first server");
  assert.equal(store.list(OTHER_TARGET.key).length, 0);
  const server = fakeIntakeServer();
  const other = createIntakeClient({ target: OTHER_TARGET, token: TOKEN, fetch: server.fetch });
  await assert.rejects(
    send({ store, client: other, environmentId: "env-a" }, record),
    /different server or conversation/,
  );
  assert.equal(server.state.requests.length, 0);
});

test("unreadable or older-version records are reported, kept, and never shown as nothing", async () => {
  const backing = new Map();
  const store = createPendingStore(memoryStorage(backing));
  const good = await recordIntent(store, A, "readable");
  const prefix = [...backing.keys()][0].slice(0, -good.commandId.length);
  backing.set(`${prefix}cmd-corrupt`, "{not json");
  backing.set(
    `${prefix}cmd-v1`,
    JSON.stringify({ v: 1, targetKey: TARGET.key, commandId: "cmd-v1" }),
  );
  assert.deepEqual(store.unreadable(TARGET.key).toSorted(), ["cmd-corrupt", "cmd-v1"]);
  assert.equal(store.list(TARGET.key).length, 1);
  store.prune(TARGET.key);
  assert.ok(
    backing.has(`${prefix}cmd-corrupt`) && backing.has(`${prefix}cmd-v1`),
    "left untouched",
  );
});

test("retention drops only old accepted records, never unresolved ones", async () => {
  const store = createPendingStore(memoryStorage());
  const unresolved = store.save(await freezeIntent(A, "still unknown", "keep-me", 0));
  for (let i = 0; i < RETAINED_SETTLED + 5; i += 1) {
    const r = await freezeIntent(A, `done ${i}`, `done-${String(i).padStart(3, "0")}`, i + 1);
    store.save(acceptedRecord(r, i + 1));
  }
  store.prune(TARGET.key);
  const left = store.list(TARGET.key);
  assert.equal(left.filter((r) => r.state === "accepted").length, RETAINED_SETTLED);
  assert.ok(left.some((r) => r.commandId === unresolved.commandId));
  assert.ok(!left.some((r) => r.commandId === "done-000"), "oldest settled record pruned");
});

test("unconfirmed records cannot be dismissed", async () => {
  const store = createPendingStore(memoryStorage());
  store.dismiss(await recordIntent(store, A, "unknown outcome"));
  assert.equal(store.list(TARGET.key).length, 1);
});

test("work finishing after a connection switch never shows the old target's records", async () => {
  const store = createPendingStore(memoryStorage());
  await recordIntent(store, A, "for A");
  const live = { id: 1, key: TARGET.key };
  const before = takeSnapshot(store, live);
  live.id = 2; // the user switched to B while A's send was in flight
  live.key = OTHER_TARGET.key;
  assert.deepEqual(visibleFor(before, 2).list, [], "a stale snapshot is not shown");
  const late = takeSnapshot(store, live); // the late completion refreshes
  assert.deepEqual(late.list, []);
  assert.equal(visibleFor(late, 2).list.length, 0);
});

test("drafts are tab-local and loading anything sends nothing", async () => {
  const server = fakeIntakeServer();
  createIntakeClient({ target: TARGET, token: TOKEN, fetch: server.fetch });
  const tabA = memoryStorage(); // sessionStorage is per tab
  saveDraft(tabA, TARGET.key, "half written");
  assert.equal(loadDraft(tabA, TARGET.key), "half written");
  assert.equal(loadDraft(memoryStorage(), TARGET.key), "");
  assert.equal(loadDraft(tabA, OTHER_TARGET.key), "");
  const pending = createPendingStore(memoryStorage());
  await recordIntent(pending, A, "saved, never auto-sent");
  pending.list(TARGET.key);
  assert.equal(server.state.requests.length, 0, "no request without an explicit send or check");
});
