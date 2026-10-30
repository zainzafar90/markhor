import assert from "node:assert/strict";
import { test } from "node:test";

import { markhorKeyFor, migrateLegacyKeys, type MigrationStorage } from "./legacy-key-migration.ts";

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

  assert.deepEqual(result, { moved: 2, failed: 0 });
  assert.equal(storage.getItem("markhor.theme"), "dark");
  assert.equal(storage.getItem("markhor.draft:c1"), "hi");
  assert.equal(storage.getItem("zenro.theme"), null);
  assert.equal(storage.getItem("other"), "x");
});

test("a key already under the new name is not overwritten", () => {
  const storage = fakeStorage({ "zenro.theme": "old", "markhor.theme": "new" });

  migrateLegacyKeys(storage);
  assert.equal(storage.getItem("markhor.theme"), "new");
  assert.equal(storage.getItem("zenro.theme"), null);
});

test("a failed write keeps the old key", () => {
  const storage = fakeStorage({ "zenro.theme": "dark" }, "markhor.theme");
  const result = migrateLegacyKeys(storage);

  assert.deepEqual(result, { moved: 0, failed: 1 });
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
