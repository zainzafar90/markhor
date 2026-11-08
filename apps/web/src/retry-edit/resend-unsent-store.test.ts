import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-test-kit.ts";
import { unsentRecords } from "./resend-unsent-record.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

const REQUEST = {
  command_id: "01920000-0000-7000-8000-000000000001",
  block_id: "cmd:a",
  expected: 4,
};

test("text held after a rewind survives a reload because it lives in storage", () => {
  const storage = memoryStorage();

  createUnsentStore(storage).begin("c1", "fix the build", null);

  assert.equal(createUnsentStore(storage).list("c1")[0]?.text, "fix the build");
});

test("each chat keeps its own records", () => {
  const store = createUnsentStore(memoryStorage());

  store.begin("c1", "one", null);

  assert.deepEqual(store.list("c2"), []);
});

test("two operations in one chat keep two records and one can go without the other", () => {
  const store = createUnsentStore(memoryStorage());
  const first = store.begin("c1", "one", null).record;
  const second = store.begin("c1", "two", null).record;

  store.remove("c1", first.id);

  assert.deepEqual(
    store.list("c1").map((each) => each.id),
    [second.id],
  );
});

test("reading twice gives the same value so React does not re-render", () => {
  const store = createUnsentStore(memoryStorage());

  store.begin("c1", "one", null);

  assert.equal(store.list("c1"), store.list("c1"));
});

test("a failure reason is shown but is not stored", () => {
  const storage = memoryStorage();
  const store = createUnsentStore(storage);
  const held = store.begin("c1", "one", null).record;

  store.fail("c1", held.id, "still connecting");

  assert.equal(store.list("c1")[0]?.reason, "still connecting");
  assert.equal(createUnsentStore(storage).list("c1")[0]?.reason, null);
});

test("listeners hear a begin and a remove", () => {
  const store = createUnsentStore(memoryStorage());
  let heard = 0;
  const stop = store.subscribe("c1", () => {
    heard += 1;
  });
  const held = store.begin("c1", "one", null).record;

  store.remove("c1", held.id);
  stop();
  store.begin("c1", "two", null);

  assert.equal(heard, 2);
});

test("a browser that cannot save says so instead of holding the text silently", () => {
  const base = memoryStorage();
  const storage = {
    ...base,
    setItem: () => {
      throw new Error("quota");
    },
  };

  assert.equal(createUnsentStore(storage).begin("c1", "one", null).kind, "unsaved");
});

test("a rewind request held with the text survives a reload under its own id", () => {
  const storage = memoryStorage();

  createUnsentStore(storage).begin("c1", null, REQUEST);

  const back = createUnsentStore(storage).list("c1");

  assert.equal(back[0]?.id, REQUEST.command_id);
  assert.equal(back[0]?.text, null);
  assert.deepEqual(back[0]?.rewind, REQUEST);
});

test("settling keeps the send id for the same words and starts a new one for changed words", () => {
  const store = createUnsentStore(memoryStorage());
  const held = store.begin("c1", "one", null).record;
  const same = store.settle("c1", held.id, "one").record;
  const reworded = store.settle("c1", held.id, "two").record;

  assert.equal(same.sendId, held.sendId);
  assert.notEqual(reworded.sendId, held.sendId);
});

test("text saved by an earlier version is kept, shown and moved to its own record", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.resend-unsent:c1", "my old edit");

  const first = createUnsentStore(storage).list("c1");
  const again = createUnsentStore(storage).list("c1");

  assert.equal(first[0]?.text, "my old edit");
  assert.equal(again.length, 1);
  assert.equal(again[0]?.sendId, first[0]?.sendId);
  assert.equal(storage.getItem("markhor.resend-unsent:c1"), null);
});

test("an upgrade never touches an intent another tab stored meanwhile", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.resend-unsent:c1", "my old edit");
  createUnsentStore(storage).begin("c1", "new edit", REQUEST);

  const records = createUnsentStore(storage).list("c1");
  const migrated = records.find((each) => each.text === "my old edit");

  assert.equal(migrated?.id, `legacy-${migrated?.sendId}`);

  assert.deepEqual(
    records.map((each) => each.id).toSorted(),
    [REQUEST.command_id, migrated?.id].toSorted(),
  );
});

test("a change made behind the store shows after refreshAll and not before", () => {
  const storage = memoryStorage();
  const store = createUnsentStore(storage);
  const seen = store.list("c1");

  createUnsentStore(storage).begin("c1", "from another tab", null);

  assert.equal(store.list("c1"), seen);

  store.refreshAll();

  assert.equal(store.list("c1")[0]?.text, "from another tab");
});

test("reading does not scan storage again until something changes", () => {
  const base = memoryStorage();
  let scans = 0;
  const storage = {
    getItem: base.getItem,
    setItem: base.setItem,
    removeItem: base.removeItem,
    get length() {
      return base.length;
    },
    key: (index: number) => {
      scans += 1;

      return base.key(index);
    },
  };
  const store = createUnsentStore(storage);

  store.begin("c1", "one", null);
  store.list("c1");

  const after = scans;

  store.list("c1");
  store.list("c1");

  assert.equal(scans, after);
});

test("the failed command a send retries survives a reload and a settle", () => {
  const storage = memoryStorage();
  const retryOf = "01890a5d-ac96-774b-bcce-b302099a8057";
  const held = createUnsentStore(storage).begin("c1", null, REQUEST, undefined, retryOf).record;
  const reloaded = createUnsentStore(storage);

  assert.equal(reloaded.list("c1")[0]?.retryOf, retryOf);

  reloaded.settle("c1", held.id, "again");

  assert.equal(createUnsentStore(storage).list("c1")[0]?.retryOf, retryOf);
  assert.equal(createUnsentStore(memoryStorage()).begin("c1", "x", null).record.retryOf, null);
});

const FILE = "01920000-0000-7000-8000-0000000000f1";

test("copied files are kept with the record across a reload and a settle", () => {
  const storage = memoryStorage();
  const held = createUnsentStore(storage).begin("c1", null, REQUEST, undefined, undefined, [FILE]);
  const reloaded = createUnsentStore(storage);

  assert.deepEqual(reloaded.list("c1")[0]?.attachments, [FILE]);

  reloaded.settle("c1", held.record.id, "edited");

  assert.deepEqual(reloaded.list("c1")[0]?.attachments, [FILE]);
});

test("a record saved before files were kept reads with none", () => {
  const storage = memoryStorage();
  const key = unsentRecords.key("c1", "old");

  storage.setItem(
    key,
    JSON.stringify({ id: "old", text: "hi", send_id: FILE, rewind: null, retry_of: null }),
  );

  assert.deepEqual(createUnsentStore(storage).list("c1")[0]?.attachments, []);
});

test("the images-as-files choice survives a reload and a settle", () => {
  const storage = memoryStorage();
  const held = createUnsentStore(storage).begin("c1", null, REQUEST, undefined, undefined, [FILE], {
    imagesAsFiles: true,
  });
  const reloaded = createUnsentStore(storage);

  assert.equal(reloaded.list("c1")[0]?.imagesAsFiles, true);

  reloaded.settle("c1", held.record.id, "edited");

  assert.equal(createUnsentStore(storage).list("c1")[0]?.imagesAsFiles, true);
  assert.equal(
    createUnsentStore(memoryStorage()).begin("c1", "x", null).record.imagesAsFiles,
    false,
  );
});
