import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../settings/device-storage.ts";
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

test("a rewind request held with the text survives a reload", () => {
  const storage = memory();
  const request = {
    command_id: "01920000-0000-7000-8000-000000000001",
    block_id: "cmd:a",
    expected: 4,
  };

  createUnsentStore(storage).hold("c1", null, request);

  const back = createUnsentStore(storage).read("c1");

  assert.equal(back?.text, null);
  assert.deepEqual(back?.rewind, request);
});

test("the send id survives a reload and a second hold of the same text", () => {
  const storage = memory();
  const first = createUnsentStore(storage).hold("c1", "one");
  const second = createUnsentStore(storage).hold("c1", "one");

  assert.equal(first.sendId, second.sendId);
  assert.equal(createUnsentStore(storage).read("c1")?.sendId, first.sendId);
});

test("text saved by an earlier version is kept, shown and moved to the new format", () => {
  const storage = memory();

  storage.setItem("zenro.resend-unsent:c1", "my old edit");

  const first = createUnsentStore(storage).read("c1");
  const again = createUnsentStore(storage).read("c1");

  assert.equal(first?.text, "my old edit");
  assert.equal(first?.rewind, null);
  assert.equal(again?.sendId, first?.sendId);
  assert.ok(storage.getItem("zenro.resend-unsent:c1")?.startsWith("{"));
});

test("a screen's send id survives another tab clearing the record", () => {
  const store = createUnsentStore(memory());
  const held = store.hold("c1", "one");

  store.clear("c1");

  const again = store.hold("c1", "one", null, { sendId: held.sendId, text: "one" });
  const reworded = store.hold("c1", "two", null, { sendId: held.sendId, text: "one" });

  assert.equal(again.sendId, held.sendId);
  assert.notEqual(reworded.sendId, held.sendId);
});
