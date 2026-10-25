import assert from "node:assert/strict";
import { test } from "node:test";

import { notifyState, readNotifyEnabled, saveNotifyEnabled } from "./notify-setting.ts";

function memory(): Pick<Storage, "getItem" | "setItem" | "removeItem"> {
  const values = new Map<string, string>();

  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
    removeItem: (key) => void values.delete(key),
  };
}

test("notifications are on only when switched on and granted by the browser", () => {
  assert.equal(notifyState("granted", true), "on");
  assert.equal(notifyState("granted", false), "off");
  assert.equal(notifyState("default", true), "off");
  assert.equal(notifyState("denied", true), "blocked");
  assert.equal(notifyState(null, true), "unsupported");
});

test("the switch is remembered per device and starts off", () => {
  const storage = memory();

  assert.equal(readNotifyEnabled(storage), false);
  assert.equal(saveNotifyEnabled(storage, true), true);
  assert.equal(readNotifyEnabled(storage), true);
  assert.equal(saveNotifyEnabled(storage, false), true);
  assert.equal(readNotifyEnabled(storage), false);
  assert.equal(saveNotifyEnabled(null, true), false);
});
