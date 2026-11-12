import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import { activeRegistration } from "./push-browser.ts";
import { PushDeviceFake, SUBSCRIPTION_ID, deferred } from "./push-device-fake.ts";
import { forgetPushDevice, turnPushOff, turnPushOn } from "./push-device.ts";
import { readPushRecord, readPushState, savePushRecord } from "./push-record.ts";

test("opting out invalidates a resync paused before browser registration", async () => {
  const fake = new PushDeviceFake();
  const key = deferred<ApiResult<string>>();
  const fetching = deferred<void>();

  fake.install();
  savePushRecord(fake.storage, SUBSCRIPTION_ID);
  fake.key = () => {
    fetching.resolve();

    return key.promise;
  };

  const resync = turnPushOn(fake.api, false);

  await fetching.promise;

  const off = turnPushOff(fake.api, SUBSCRIPTION_ID);

  key.resolve({ kind: "ok", status: 200, value: "AQID" });

  const [refreshed, disabled] = await Promise.all([resync, off]);

  assert.equal(disabled.kind, "off");
  assert.notEqual(refreshed.kind, "on");
  assert.equal(fake.active, false);
  assert.equal(fake.serverSubscribed, false);
  assert.equal(readPushRecord(fake.storage), null);
});

test("a lost subscribe reply rolls back browser delivery before reporting failure", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  fake.save = async () => ({ kind: "unknown", reason: "reply lost after commit" });

  const result = await turnPushOn(fake.api, true);

  assert.equal(result.kind, "failed");
  assert.equal(fake.active, false);
});

test("authentication cleanup unsubscribes the browser even without a local server id", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  await forgetPushDevice();

  assert.equal(fake.active, false);
});

test("failed local persistence cannot leave a newly enabled browser subscription active", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  fake.storageFails = true;

  const result = await turnPushOn(fake.api, true);

  assert.notEqual(result.kind, "on");
  assert.equal(fake.active, false);
});

test("a browser refusal to unsubscribe never reports notifications off", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  fake.unsubscribeSucceeds = false;

  const result = await turnPushOff(fake.api, SUBSCRIPTION_ID);

  assert.notEqual(result.kind, "off");
  assert.equal(fake.active, true);
});

test("opting out also cancels an enable whose server commit already happened", async () => {
  const fake = new PushDeviceFake();
  const committed = deferred<void>();
  const reply = deferred<ApiResult<string>>();

  fake.install();
  fake.save = () => {
    committed.resolve();

    return reply.promise;
  };

  const enabling = turnPushOn(fake.api, true);

  await committed.promise;

  const disabling = turnPushOff(fake.api, null);

  reply.resolve({ kind: "ok", status: 200, value: SUBSCRIPTION_ID });

  const [enabled, disabled] = await Promise.all([enabling, disabling]);

  assert.equal(enabled.kind, "off");
  assert.equal(disabled.kind, "off");
  assert.equal(fake.active, false);
  assert.equal(fake.serverSubscribed, false);
  assert.equal(readPushRecord(fake.storage), null);
});

test("failed record saving after a server commit rolls back both registrations", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  fake.save = async () => {
    fake.storageFails = true;

    return { kind: "ok", status: 200, value: SUBSCRIPTION_ID };
  };

  const outcome = await turnPushOn(fake.api, true);

  assert.equal(outcome.kind, "failed");
  assert.equal(fake.active, false);
  assert.equal(fake.serverSubscribed, false);
});

test("successful consent and registration survive a background resync", async () => {
  const fake = new PushDeviceFake();

  fake.install();

  assert.equal((await turnPushOn(fake.api, true)).kind, "on");
  assert.equal(readPushRecord(fake.storage), SUBSCRIPTION_ID);
  assert.equal((await turnPushOn(fake.api, false)).kind, "on");

  await turnPushOff(fake.api, SUBSCRIPTION_ID);

  assert.equal((await turnPushOn(fake.api, false)).kind, "off");
  assert.equal(fake.active, false);
});

test("an uncertain rollback remains visible after reloading local settings", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  fake.unsubscribeSucceeds = false;
  fake.save = async () => ({ kind: "unknown", reason: "reply lost after commit" });

  assert.equal((await turnPushOn(fake.api, true)).kind, "unknown");
  assert.equal(readPushState(fake.storage), "unknown");

  fake.unsubscribeSucceeds = true;

  await turnPushOff(fake.api, null);

  assert.equal(readPushState(fake.storage), "off");
});

test("failed first-enable key fetching also cleans up an unrecorded browser subscription", async () => {
  const fake = new PushDeviceFake();

  fake.install();
  fake.key = async () => ({ kind: "unknown", reason: "key fetch failed" });

  const result = await turnPushOn(fake.api, true);

  assert.equal(result.kind, "failed");
  assert.equal(fake.active, false);
});

function fakeReady(ready: Promise<unknown>): void {
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { serviceWorker: { ready } },
  });
}

test("a worker that never activates fails push instead of hanging", async () => {
  fakeReady(new Promise(() => {}));

  await assert.rejects(activeRegistration(10), /no active service worker after 10 ms/);
});

test("an active worker's registration is returned", async () => {
  const registration = { scope: "/" };

  fakeReady(Promise.resolve(registration));

  assert.equal(await activeRegistration(10), registration);
});
