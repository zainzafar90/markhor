import assert from "node:assert/strict";
import { test } from "node:test";

import type { TodoItem, TodoStatus } from "../contract/run/todo-contract.ts";
import {
  staleLabel,
  todoLabel,
  todoRows,
  todoSignature,
  todoSummary,
  type TodoRow,
} from "./todo-model.ts";

const CLOSED = { earlier: false, later: false };

function list(statuses: TodoStatus[]): TodoItem[] {
  return statuses.map((status, index) => ({ id: null, text: `Step ${index}`, status }));
}

function shape(rows: TodoRow[]): string[] {
  return rows.map((row) => (row.kind === "item" ? `#${row.index}` : `${row.side}:${row.count}`));
}

test("current is the first in-progress item, else the first unfinished one", () => {
  assert.equal(todoSummary(list(["completed", "pending", "in_progress"])).current, 2);
  assert.equal(todoSummary(list(["completed", "pending", "pending"])).current, 1);
  assert.equal(todoSummary(list(["completed", "completed"])).current, null);
});

test("a finished list counts n of n and an empty list is not finished", () => {
  assert.deepEqual(todoSummary(list(["completed", "completed"])), {
    total: 2,
    done: 2,
    current: null,
    finished: true,
  });
  assert.equal(todoSummary([]).finished, false);
});

test("six items or fewer never fold", () => {
  const items = list(["pending", "pending", "pending", "pending", "pending", "pending"]);

  assert.equal(todoRows(items, todoSummary(items), CLOSED).length, 6);
});

test("a long list shows three around the current item with fold rows", () => {
  const statuses: TodoStatus[] = [
    ...Array<TodoStatus>(40).fill("completed"),
    "in_progress",
    ...Array<TodoStatus>(59).fill("pending"),
  ];
  const items = list(statuses);

  assert.deepEqual(shape(todoRows(items, todoSummary(items), CLOSED)), [
    "earlier:39",
    "#39",
    "#40",
    "#41",
    "later:58",
  ]);
});

test("the window clamps at both ends and a finished list shows its last three", () => {
  const first = list(["in_progress", ...Array<TodoStatus>(9).fill("pending")]);
  const done = list(Array<TodoStatus>(10).fill("completed"));

  assert.deepEqual(shape(todoRows(first, todoSummary(first), CLOSED)), [
    "#0",
    "#1",
    "#2",
    "later:7",
  ]);
  assert.deepEqual(shape(todoRows(done, todoSummary(done), CLOSED)), [
    "earlier:7",
    "#7",
    "#8",
    "#9",
  ]);
});

test("opening a fold shows its items in the agent's order", () => {
  const items = list([
    "completed",
    "completed",
    "completed",
    "in_progress",
    "pending",
    "pending",
    "pending",
  ]);
  const rows = todoRows(items, todoSummary(items), { earlier: true, later: false });

  assert.deepEqual(shape(rows), ["#0", "#1", "#2", "#3", "#4", "later:2"]);
});

test("the signature changes with text or status, not with ids", () => {
  const items = list(["pending"]);
  const withId = items.map((item) => ({ ...item, id: "7" }));
  const progressed = list(["in_progress"]);

  assert.equal(todoSignature(items), todoSignature(withId));
  assert.notEqual(todoSignature(items), todoSignature(progressed));
});

test("the screen reader label names progress and the current item", () => {
  const items = list(["completed", "in_progress", "pending"]);

  assert.equal(todoLabel(items, todoSummary(items)), "1 of 3 complete. Current: Step 1");
});

test("an offline list says it may be out of date, a connected one is unchanged", () => {
  assert.equal(staleLabel("1 of 3 complete.", null), "1 of 3 complete.");
  assert.equal(
    staleLabel("1 of 3 complete.", "Not connected"),
    "1 of 3 complete. Offline, may be out of date.",
  );
});
