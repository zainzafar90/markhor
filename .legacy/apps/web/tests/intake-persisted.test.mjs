// Persisted records are validated before anything trusts them. Each case
// starts from a record the real flow stored (current version 3), damages one
// field in storage, and checks that the record is reported unreadable, kept
// byte for byte, and never listed, rendered as accepted, sent, hidden or
// pruned. The view only receives `takeSnapshot` output, so the list it gets
// is the boundary the pending list renders from.

import assert from "node:assert/strict";
import { test } from "node:test";
import { createIntakeClient } from "../src/intake/intake-api.ts";
import { RETAINED_SETTLED, createPendingStore } from "../src/intake/pending-store.ts";
import { takeSnapshot } from "../src/intake/record-snapshot.ts";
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

async function stored({ accept }) {
  const backing = new Map();
  const store = createPendingStore(memoryStorage(backing));
  const server = fakeIntakeServer();
  const real = createIntakeClient({ target: TARGET, token: TOKEN, fetch: server.fetch });
  // Counts submit calls directly, independent of what the fake server parses.
  const calls = { submit: 0 };
  const submit = (body) => {
    calls.submit += 1;
    return real.submit(body);
  };
  const deps = { store, client: { ...real, submit }, environmentId: "env-a" };
  const frozen = await recordIntent(store, bindingFor(TARGET), "stored for real");
  const record = accept ? await send(deps, frozen) : frozen;
  assert.equal(record.state, accept ? "accepted" : "unconfirmed");
  const key = [...backing.keys()].find((k) => k.endsWith(record.commandId));
  return { backing, store, server, deps, calls, record, key, unconfirmed: frozen };
}

/** Writes damaged bytes, then proves every path leaves them alone. */
async function assertQuarantined(name, t, raw) {
  const { backing, store, server, deps, calls, record, unconfirmed, key } = t;
  const id = record.commandId;
  backing.set(key, raw);
  const view = takeSnapshot(store, { id: 1, key: TARGET.key });
  assert.deepEqual(view, { connectionId: 1, list: [], unreadable: [id] }, name);
  assert.equal(store.get(TARGET.key, id), null, name);
  assert.equal(store.dismiss(record), false, `${name}: Hide`);
  store.prune(TARGET.key);
  assert.throws(() => store.save(record), /left untouched/, `${name}: save`);
  const [requests, submits] = [server.state.requests.length, calls.submit];
  // `unconfirmed` is the caller's stale, undamaged copy of the intent.
  await assert.rejects(send(deps, unconfirmed), /left untouched/, `${name}: send`);
  assert.equal(calls.submit, submits, `${name}: submit never called`);
  assert.equal(server.state.requests.length, requests, `${name}: no request`);
  assert.equal(backing.get(key), raw, `${name}: bytes unchanged`);
}

const receiptWith = (r, fields) => ({ ...r, receipt: { ...r.receipt, ...fields } });
const ACCEPTED_DAMAGE = {
  "empty receipt": (r) => ({ ...r, receipt: {} }),
  "missing receipt": ({ receipt: _receipt, ...r }) => r,
  "null receipt": (r) => ({ ...r, receipt: null }),
  "receipt without snapshot": (r) => receiptWith(r, { snapshot: undefined }),
  "non-string snapshot model": (r) =>
    receiptWith(r, { snapshot: { ...r.receipt.snapshot, model: 7 } }),
  "non-numeric queue position": (r) => receiptWith(r, { queue_position: "1" }),
  "another command's receipt": (r) => receiptWith(r, { command_id: "web-someone-else" }),
  "another conversation's receipt": (r) => receiptWith(r, { conversation_id: "conv-2" }),
  "another kind's receipt": (r) => receiptWith(r, { kind: "steer" }),
  "another intent's receipt": (r) => receiptWith(r, { fingerprint: "0".repeat(64) }),
  "non-string problem": (r) => ({ ...r, problem: 5 }),
  "missing problem": ({ problem: _problem, ...r }) => r,
  "non-string status": (r) => ({ ...r, status: {} }),
  // The receipt below stays complete and matching: only the state is wrong.
  "unknown state with a matching receipt": (r) => ({ ...r, state: "garbage" }),
  "missing state with a matching receipt": ({ state: _state, ...r }) => r,
};

test("an accepted record without a complete receipt for its own intent is unreadable", async (t) => {
  for (const [name, damage] of Object.entries(ACCEPTED_DAMAGE)) {
    await t.test(name, async () => {
      const s = await stored({ accept: true });
      await assertQuarantined(name, s, JSON.stringify(damage(JSON.parse(s.backing.get(s.key)))));
    });
  }
});

const body = (r, fields) => ({ ...r, body: JSON.stringify({ ...JSON.parse(r.body), ...fields }) });
const INTENT_DAMAGE = {
  "body for another command ID": (r) => body(r, { command_id: "web-someone-else" }),
  "body with other text": (r) => body(r, { text: "not what the list shows" }),
  "body for another kind": (r) => body(r, { kind: "steer" }),
  // The server honours these settings, fingerprints and queues them: executable extras.
  "body with an added model override": (r) => body(r, { settings: { model: "other-model" } }),
  "body with an added permission-policy override": (r) =>
    body(r, { settings: { permission_policy_ref: "policy:other" } }),
  "body bound to another environment": (r) => ({ ...r, environmentId: "env-b" }),
  "record for another target": (r) => ({ ...r, targetKey: OTHER_TARGET.key }),
  "unconfirmed record carrying a receipt": (r) => ({ ...acceptedRecord(r), state: "unconfirmed" }),
  "conflict record carrying a receipt": (r) => ({ ...acceptedRecord(r), state: "conflict" }),
  "non-string body": (r) => ({ ...r, body: { command_id: r.commandId } }),
};

test("a record whose frozen intent disagrees with its own fields is unreadable and never sent", async (t) => {
  for (const [name, damage] of Object.entries(INTENT_DAMAGE)) {
    await t.test(name, async () => {
      const s = await stored({ accept: false });
      await assertQuarantined(name, s, JSON.stringify(damage(JSON.parse(s.backing.get(s.key)))));
    });
  }
});

test("a record stored under another command's key is unreadable, not a duplicate", async () => {
  const t = await stored({ accept: true });
  const raw = t.backing.get(t.key);
  const moved = `${t.key.slice(0, -t.record.commandId.length)}web-moved`;
  t.backing.set(moved, raw);
  const view = takeSnapshot(t.store, { id: 1, key: TARGET.key });
  assert.deepEqual(view.unreadable, ["web-moved"]);
  assert.deepEqual(
    view.list.map((r) => r.commandId),
    [t.record.commandId],
  );
  assert.equal(t.store.get(TARGET.key, "web-moved"), null);
  assert.equal(t.store.dismiss(t.record), true, "Hide removes only the record's own key");
  assert.equal(t.backing.get(moved), raw, "the misplaced copy is left untouched");
});

test("retention never prunes a damaged accepted record, even the oldest", async () => {
  const backing = new Map();
  const store = createPendingStore(memoryStorage(backing));
  const A = bindingFor(TARGET);
  const damaged = acceptedRecord(await freezeIntent(A, "oldest", "web-damaged", 0));
  const key = `zenro.intake.v1.cmd.${encodeURIComponent(TARGET.key)}.web-damaged`;
  const raw = JSON.stringify({ ...damaged, receipt: {} });
  backing.set(key, raw);
  for (let i = 0; i < RETAINED_SETTLED + 2; i += 1) {
    const id = `web-done-${String(i).padStart(3, "0")}`;
    store.save(acceptedRecord(await freezeIntent(A, `done ${i}`, id, i + 1), i + 1));
  }
  store.prune(TARGET.key);
  assert.equal(backing.get(key), raw, "the damaged record is kept byte for byte");
  assert.equal(store.list(TARGET.key).length, RETAINED_SETTLED, "valid history is still trimmed");
  assert.deepEqual(store.unreadable(TARGET.key), ["web-damaged"]);
});

test("control: a really accepted record is listed with its receipt and may be hidden", async () => {
  const t = await stored({ accept: true });
  const view = takeSnapshot(t.store, { id: 1, key: TARGET.key });
  assert.deepEqual(view.unreadable, []);
  assert.equal(view.list.length, 1);
  const [shown] = view.list;
  assert.equal(shown.state, "accepted");
  assert.equal(shown.receipt.command_id, t.record.commandId);
  assert.equal(shown.receipt.fingerprint, t.record.fingerprint);
  assert.equal(shown.receipt.snapshot.model, "synthetic-fixture-model");
  assert.equal(t.store.dismiss(shown), true);
  assert.deepEqual(t.store.list(TARGET.key), []);
});
