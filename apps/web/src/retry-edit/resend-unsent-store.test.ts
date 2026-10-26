import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../markdown/code-run-setting.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

function memory(): SettingStorage & { data: Map<string, string> } {
  const data = new Map<string, string>();

  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

test("text held after a rewind survives a reload because it lives in storage", () => {
  const storage = memory();

  createUnsentStore(storage).hold("c1", "fix the build");

  assert.equal(createUnsentStore(storage).read("c1")?.text, "fix the build");
});

test("each chat keeps its own unsent text", () => {
  const store = createUnsentStore(memory());

  store.hold("c1", "one");

  assert.equal(store.read("c2"), null);
});

test("reading twice gives the same value so React does not re-render", () => {
  const store = createUnsentStore(memory());

  store.hold("c1", "one");

  assert.equal(store.read("c1"), store.read("c1"));
});

test("clearing removes the text and the storage key", () => {
  const storage = memory();
  const store = createUnsentStore(storage);

  store.hold("c1", "one");
  store.clear("c1");

  assert.equal(store.read("c1"), null);
  assert.equal(storage.data.size, 0);
});

test("a failure reason is shown but is not stored", () => {
  const storage = memory();
  const store = createUnsentStore(storage);

  store.hold("c1", "one");
  store.fail("c1", "still connecting");

  assert.equal(store.read("c1")?.reason, "still connecting");
  assert.equal(createUnsentStore(storage).read("c1")?.reason, null);
});

test("listeners hear a hold and a clear", () => {
  const store = createUnsentStore(memory());
  let heard = 0;
  const stop = store.subscribe("c1", () => {
    heard += 1;
  });

  store.hold("c1", "one");
  store.clear("c1");
  stop();
  store.hold("c1", "two");

  assert.equal(heard, 2);
});

test("a browser that cannot save says so instead of holding the text silently", () => {
  const storage: SettingStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("quota");
    },
    removeItem: () => {},
  };
  const held = createUnsentStore(storage).hold("c1", "one");

  assert.equal(held.kind, "unsaved");
});
