import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-test-kit.ts";
import { createRunOperations, OPERATION_DAYS } from "./schedule-run-operation.ts";

function ready(operation: ReturnType<ReturnType<typeof createRunOperations>["begin"]>): string {
  assert.equal(operation.kind, "ready");

  return operation.kind === "ready" ? operation.id : "";
}

test("a reload before the server answered retries with the same operation id", () => {
  const shared = memoryStorage();
  const first = ready(createRunOperations(shared).begin("t1"));

  assert.equal(ready(createRunOperations(shared).begin("t1")), first);
});

test("a confirmed run frees the task for a new click with a new id", () => {
  const shared = memoryStorage();
  const operations = createRunOperations(shared);
  const first = ready(operations.begin("t1"));

  operations.settled("t1", first);

  assert.notEqual(ready(createRunOperations(shared).begin("t1")), first);
});

test("a late answer for an old click leaves the newer click's record alone", () => {
  const shared = memoryStorage();
  const operations = createRunOperations(shared);
  const x = ready(operations.begin("t1"));

  operations.settled("t1", x);

  const y = ready(operations.begin("t1"));

  operations.settled("t1", x);

  assert.equal(ready(operations.begin("t1")), y);
});

test("tasks do not share an operation id", () => {
  const operations = createRunOperations(memoryStorage());

  assert.notEqual(ready(operations.begin("t1")), ready(operations.begin("t2")));
});

test("no kept id, no run: blocked or full storage refuses", () => {
  const base = memoryStorage();
  const full = {
    ...base,
    setItem: () => {
      throw new Error("quota");
    },
  };

  assert.equal(createRunOperations(null).begin("t1").kind, "unsaved");
  assert.equal(createRunOperations(full).begin("t1").kind, "unsaved");
});

test("an id older than the retry window is dropped before the server's receipt can expire", () => {
  const shared = memoryStorage();
  let clock = 1_000_000;
  const operations = createRunOperations(shared, () => clock);
  const first = ready(operations.begin("t1"));

  clock += (OPERATION_DAYS + 1) * 86_400_000;

  assert.notEqual(ready(operations.begin("t1")), first);
  assert.ok(OPERATION_DAYS < 30);
});
