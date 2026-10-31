import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../../settings/device-storage.ts";
import { createFlagStore } from "./rich-flag-store.ts";

function memory(
  initial: Record<string, string> = {},
): SettingStorage & { data: Map<string, string> } {
  const data = new Map(Object.entries(initial));

  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

/* the shared store listens for other tabs on window */
Object.assign(globalThis, {
  window: { addEventListener: () => undefined, removeEventListener: () => undefined },
});

const BROKEN: SettingStorage = {
  getItem: () => {
    throw new Error("blocked");
  },
  setItem: () => {
    throw new Error("blocked");
  },
  removeItem: () => {
    throw new Error("blocked");
  },
};

test("a stored 1 reads as on and nothing reads as off, so the default is off", () => {
  assert.equal(createFlagStore("k", () => memory({ k: "1" })).get(), true);
  assert.equal(createFlagStore("k", () => memory()).get(), false);
});

test("turning on stores 1 and tells subscribers once", () => {
  const storage = memory();
  const store = createFlagStore("k", () => storage);
  let calls = 0;

  store.subscribe(() => (calls += 1));

  assert.equal(store.set(true), true);
  assert.equal(storage.data.get("k"), "1");
  assert.equal(store.get(), true);
  assert.equal(calls, 1);
});

test("turning off removes the key, so the stored state is the default again", () => {
  const storage = memory({ k: "1" });
  const store = createFlagStore("k", () => storage);

  store.set(false);

  assert.equal(storage.data.has("k"), false);
  assert.equal(store.get(), false);
});

test("a blocked store still flips for this session and reports the lost save", () => {
  const store = createFlagStore("k", () => BROKEN);

  assert.equal(store.get(), false);
  assert.equal(store.set(true), false);
  assert.equal(store.get(), true);
});

test("an unsubscribed listener hears nothing", () => {
  const store = createFlagStore("k", () => memory());
  let calls = 0;
  const stop = store.subscribe(() => (calls += 1));

  stop();
  store.set(true);

  assert.equal(calls, 0);
});
