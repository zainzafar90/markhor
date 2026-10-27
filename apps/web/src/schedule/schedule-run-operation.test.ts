import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../settings/device-storage.ts";
import { createRunOperations } from "./schedule-run-operation.ts";

function storage(): SettingStorage {
  const data = new Map<string, string>();

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

test("a reload before the server answered retries with the same operation id", () => {
  const shared = storage();
  const first = createRunOperations(shared).current("t1");
  const afterReload = createRunOperations(shared).current("t1");

  assert.equal(afterReload, first);
});

test("a confirmed run frees the task for a new click with a new id", () => {
  const shared = storage();
  const operations = createRunOperations(shared);
  const first = operations.current("t1");

  operations.settled("t1");

  assert.notEqual(createRunOperations(shared).current("t1"), first);
});

test("tasks do not share an operation id", () => {
  const operations = createRunOperations(storage());

  assert.notEqual(operations.current("t1"), operations.current("t2"));
});

test("blocked storage still keeps the id for this page", () => {
  const operations = createRunOperations(null);

  assert.equal(operations.current("t1"), operations.current("t1"));
});
