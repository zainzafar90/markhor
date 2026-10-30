import assert from "node:assert/strict";
import { test } from "node:test";

import {
  markhorKeyFor,
  mergeDrafts,
  migrateLegacyKeys,
  type MigrationStorage,
} from "./legacy-key-migration.ts";
import { installLegacyReadFallback } from "./legacy-read-fallback.ts";

function fakeStorage(initial: Record<string, string>, failOn?: string): MigrationStorage {
  const data = new Map(Object.entries(initial));

  return {
    get length() {
      return data.size;
    },
    key: (index) => [...data.keys()][index] ?? null,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => {
      if (key === failOn) {
        throw new Error("quota");
      }

      data.set(key, value);
    },
    removeItem: (key) => {
      data.delete(key);
    },
  };
}

test("old zenro keys are copied to markhor names and then removed", () => {
  const storage = fakeStorage({ "zenro.theme": "dark", "zenro.draft:c1": "hi", other: "x" });
  const result = migrateLegacyKeys(storage);

  assert.deepEqual(result, { moved: 2, failed: 0, kept: 0 });
  assert.equal(storage.getItem("markhor.theme"), "dark");
  assert.equal(storage.getItem("markhor.draft:c1"), "hi");
  assert.equal(storage.getItem("zenro.theme"), null);
  assert.equal(storage.getItem("other"), "x");
});

test("a different old value is kept, an identical one is dropped", () => {
  const storage = fakeStorage({
    "zenro.theme": "old",
    "markhor.theme": "new",
    "zenro.same": "x",
    "markhor.same": "x",
  });
  const result = migrateLegacyKeys(storage);

  assert.deepEqual(result, { moved: 1, failed: 0, kept: 1 });
  assert.equal(storage.getItem("markhor.theme"), "new");
  assert.equal(storage.getItem("zenro.theme"), "old");
  assert.equal(storage.getItem("zenro.same"), null);
});

test("conflicting drafts are merged so neither text is lost", () => {
  const storage = fakeStorage({ "zenro.draft:c1": "old words", "markhor.draft:c1": "new words" });

  migrateLegacyKeys(storage);
  assert.equal(storage.getItem("markhor.draft:c1"), "old words\n\nnew words");
  assert.equal(storage.getItem("zenro.draft:c1"), null);
  assert.equal(mergeDrafts("a", "a b"), "a b");
  assert.equal(mergeDrafts("a b", "a"), "a b");
});

test("a failed draft merge keeps the old draft", () => {
  const storage = fakeStorage(
    { "zenro.draft:c1": "old", "markhor.draft:c1": "new" },
    "markhor.draft:c1",
  );
  const result = migrateLegacyKeys(storage);

  assert.equal(result.failed, 1);
  assert.equal(storage.getItem("zenro.draft:c1"), "old");
});

test("peer namespaced keys migrate inside their namespace", () => {
  const storage = fakeStorage({ "http://vps:1|zenro.staged:s:c1": "[]" });

  migrateLegacyKeys(storage);
  assert.equal(storage.getItem("http://vps:1|markhor.staged:s:c1"), "[]");
  assert.equal(storage.getItem("http://vps:1|zenro.staged:s:c1"), null);
  assert.equal(markhorKeyFor("http://vps:1|zenro.send.v1:e"), null);
});

test("an unmigrated key stays readable under the new name", () => {
  const data = new Map([["zenro.theme", "dark"]]);
  const proto = { getItem: (key: string) => data.get(key) ?? null };

  assert.equal(proto.getItem("markhor.theme"), null);
  installLegacyReadFallback(proto);
  assert.equal(proto.getItem("markhor.theme"), "dark");
  assert.equal(proto.getItem("markhor.other"), null);
  assert.equal(proto.getItem("markhor.send.v1:e"), null);
});

test("the shared token key is never migrated", () => {
  assert.equal(markhorKeyFor("zenro.token"), null);
});

test("a failed write keeps the old key", () => {
  const storage = fakeStorage({ "zenro.theme": "dark" }, "markhor.theme");
  const result = migrateLegacyKeys(storage);

  assert.deepEqual(result, { moved: 0, failed: 1, kept: 0 });
  assert.equal(storage.getItem("zenro.theme"), "dark");
});

test("versioned records and unsent text keep their zenro names", () => {
  for (const key of ["zenro.send.v1:e:c", "zenro.environments.v2", "zenro.resend-unsent:c1"]) {
    assert.equal(markhorKeyFor(key), null, key);
  }

  assert.equal(markhorKeyFor("zenro.todo.dismissed.x"), "markhor.todo.dismissed.x");
  assert.equal(markhorKeyFor("zenro-snapshots"), "markhor-snapshots");
  assert.equal(markhorKeyFor("zenrofoo"), null);
});
