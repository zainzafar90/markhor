import assert from "node:assert/strict";
import { test } from "node:test";

import { readPushRecord, savePushRecord } from "./push-record.ts";
import { pushSupport, type PushPlatform } from "./push-support.ts";

const ANDROID: PushPlatform = {
  secure: true,
  serviceWorker: true,
  pushManager: true,
  appleMobile: false,
  standalone: false,
};

test("Android Chrome over HTTPS can turn phone notifications on in the browser", () => {
  assert.equal(pushSupport(ANDROID), "ready");
});

test("an iPhone in Safari must add the app to the Home Screen first", () => {
  const safari = { ...ANDROID, appleMobile: true, pushManager: false };

  assert.equal(pushSupport(safari), "install-first");
  assert.equal(pushSupport({ ...safari, standalone: true, pushManager: true }), "ready");
});

test("an installed app on iOS before 16.4 has no push", () => {
  const old = { ...ANDROID, appleMobile: true, standalone: true, pushManager: false };

  assert.equal(pushSupport(old), "unsupported");
});

test("plain HTTP never offers push", () => {
  assert.equal(pushSupport({ ...ANDROID, secure: false }), "needs-https");
});

test("the device record holds only a subscription id and starts off", () => {
  const values = new Map<string, string>();
  const storage = {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
    removeItem: (key: string) => void values.delete(key),
  };
  const id = "01920000-0000-7000-8000-00000000c001";

  assert.equal(readPushRecord(storage), null);
  assert.equal(savePushRecord(storage, id), true);
  assert.equal(readPushRecord(storage), id);
  storage.setItem("markhor.push.subscription", "junk");
  assert.equal(readPushRecord(storage), null);
  assert.equal(savePushRecord(storage, null), true);
  assert.equal(savePushRecord(null, id), false);
});
