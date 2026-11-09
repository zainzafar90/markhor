import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_COMMENTS, type ReplyComment } from "./reply-comment-format.ts";
import {
  createTrayStore,
  parseStored,
  type TrayLock,
  type TrayStorage,
} from "./reply-comment-store.ts";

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

test("saved comments come back after a reload because the tray lives in storage", async () => {
  const storage = memory();

  await createTrayStore(storage).add("c1", comment("a"));

  assert.deepEqual(createTrayStore(storage).read("c1"), [comment("a")]);
});

test("each chat keeps its own tray", async () => {
  const store = createTrayStore(memory());

  await store.add("c1", comment("a"));

  assert.deepEqual(store.read("c2"), []);
});

test("reading twice gives the same list so React does not re-render", async () => {
  const store = createTrayStore(memory());

  await store.add("c1", comment("a"));

  assert.equal(store.read("c1"), store.read("c1"));
});

test("clear empties the tray and removes the key", async () => {
  const storage = memory();
  const store = createTrayStore(storage);

  await store.add("c1", comment("a"));
  await store.clear("c1");

  assert.deepEqual(store.read("c1"), []);
  assert.equal(storage.data.size, 0);
});

test("remove drops one comment and keeps the others in order", async () => {
  const store = createTrayStore(memory());

  for (const id of ["a", "b", "c"]) {
    await store.add("c1", comment(id));
  }

  await store.remove("c1", "b");

  assert.deepEqual(
    store.read("c1").map((item) => item.id),
    ["a", "c"],
  );
});

test("the 21st comment is refused and the tray is unchanged", async () => {
  const store = createTrayStore(memory());

  for (let n = 0; n < MAX_COMMENTS; n += 1) {
    await store.add("c1", comment(`${n}`));
  }

  assert.equal((await store.add("c1", comment("extra"))).kind, "full");
  assert.equal(store.read("c1").length, MAX_COMMENTS);
});

test("a storage failure is reported and nothing is shown as saved", async () => {
  const storage = memory();
  const store = createTrayStore({
    ...storage,
    setItem: () => {
      throw new Error("quota");
    },
  });

  assert.equal((await store.add("c1", comment("a"))).kind, "unsaved");
  assert.deepEqual(store.read("c1"), []);
});

test("listeners hear about adds so the tray repaints", async () => {
  const store = createTrayStore(memory());
  let heard = 0;

  store.subscribe("c1", () => (heard += 1));
  await store.add("c1", comment("a"));

  assert.equal(heard, 1);
});

/* one change at a time */
function queueLock(): TrayLock {
  let tail: Promise<unknown> = Promise.resolve();

  return (_name, work) => {
    const run = tail.then(work);

    tail = run.catch(() => undefined);
    return run;
  };
}

test("two tabs adding at once keep both comments", async () => {
  const storage = memory();
  const lock = queueLock();
  const tabA = createTrayStore(storage, lock);
  const tabB = createTrayStore(storage, lock);

  await Promise.all([tabA.add("c1", comment("a")), tabB.add("c1", comment("b"))]);

  assert.deepEqual(
    tabA.read("c1").map((item) => item.id),
    ["a", "b"],
  );
});

test("a change waits for the lock and reads storage only inside it", async () => {
  const storage = memory();
  const names: string[] = [];
  const gate = Promise.withResolvers<void>();
  const lock: TrayLock = async (name, work) => {
    names.push(name);
    await gate.promise;
    return work();
  };
  const store = createTrayStore(storage, lock);
  const pending = store.add("c1", comment("a"));

  assert.equal(storage.data.size, 0);
  gate.resolve();
  await pending;

  assert.deepEqual(names, ["markhor.reply-comments:c1"]);
  assert.equal(storage.data.size, 1);
});

test("remove and clear also take the chat's lock", async () => {
  const names: string[] = [];
  const store = createTrayStore(memory(), (name, work) => {
    names.push(name);
    return Promise.resolve(work());
  });

  await store.remove("c1", "a");
  await store.clear("c2");

  assert.deepEqual(names, ["markhor.reply-comments:c1", "markhor.reply-comments:c2"]);
});

test("corrupt or hand-edited storage reads as empty instead of crashing", () => {
  assert.deepEqual(parseStored("not json"), []);
  assert.deepEqual(parseStored('{"a":1}'), []);
  assert.deepEqual(parseStored('[{"id":1}]'), []);
  assert.deepEqual(parseStored(null), []);
});
