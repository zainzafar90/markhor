import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_COMMENTS, type ReplyComment } from "./reply-comment-format.ts";
import { createTrayStore, parseStored, type TrayStorage } from "./reply-comment-store.ts";

function memory(): TrayStorage & { data: Map<string, string> } {
  const data = new Map<string, string>();

  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

function comment(id: string): ReplyComment {
  return { id, quote: `quote ${id}`, comment: "", source: null };
}

test("saved comments come back after a reload because the tray lives in storage", () => {
  const storage = memory();

  createTrayStore(storage).add("c1", comment("a"));

  assert.deepEqual(createTrayStore(storage).read("c1"), [comment("a")]);
});

test("each chat keeps its own tray", () => {
  const store = createTrayStore(memory());

  store.add("c1", comment("a"));

  assert.deepEqual(store.read("c2"), []);
});

test("reading twice gives the same list so React does not re-render", () => {
  const store = createTrayStore(memory());

  store.add("c1", comment("a"));

  assert.equal(store.read("c1"), store.read("c1"));
});

test("clear empties the tray and removes the key", () => {
  const storage = memory();
  const store = createTrayStore(storage);

  store.add("c1", comment("a"));
  store.clear("c1");

  assert.deepEqual(store.read("c1"), []);
  assert.equal(storage.data.size, 0);
});

test("remove drops one comment and keeps the others in order", () => {
  const store = createTrayStore(memory());

  for (const id of ["a", "b", "c"]) {
    store.add("c1", comment(id));
  }

  store.remove("c1", "b");

  assert.deepEqual(
    store.read("c1").map((item) => item.id),
    ["a", "c"],
  );
});

test("the 21st comment is refused and the tray is unchanged", () => {
  const store = createTrayStore(memory());

  for (let n = 0; n < MAX_COMMENTS; n += 1) {
    store.add("c1", comment(`${n}`));
  }

  assert.equal(store.add("c1", comment("extra")).kind, "full");
  assert.equal(store.read("c1").length, MAX_COMMENTS);
});

test("a storage failure is reported and nothing is shown as saved", () => {
  const storage = memory();
  const store = createTrayStore({
    ...storage,
    setItem: () => {
      throw new Error("quota");
    },
  });

  assert.equal(store.add("c1", comment("a")).kind, "unsaved");
  assert.deepEqual(store.read("c1"), []);
});

test("listeners hear about adds so the tray repaints", () => {
  const store = createTrayStore(memory());
  let heard = 0;

  store.subscribe("c1", () => (heard += 1));
  store.add("c1", comment("a"));

  assert.equal(heard, 1);
});

test("corrupt or hand-edited storage reads as empty instead of crashing", () => {
  assert.deepEqual(parseStored("not json"), []);
  assert.deepEqual(parseStored('{"a":1}'), []);
  assert.deepEqual(parseStored('[{"id":1}]'), []);
  assert.deepEqual(parseStored(null), []);
});
