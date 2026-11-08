import assert from "node:assert/strict";
import { test } from "node:test";

import type { TodoListReply } from "../contract/run/todo-contract.ts";
import { newerTodos, todoFailed } from "./todo-model.ts";

function list(seq: number): TodoListReply {
  return { environment_id: "e", conversation_id: "c", seq, items: [], explanation: null };
}

test("a GET that finishes after a newer event keeps the event's list", () => {
  const event = list(9);

  assert.equal(newerTodos(event, list(5)), event);
});

test("a GET at or past the cached seq, or with nothing cached, is used", () => {
  const fetched = list(5);

  assert.equal(newerTodos(undefined, fetched), fetched);
  assert.equal(newerTodos(list(5), fetched), fetched);
  assert.equal(newerTodos(list(2), fetched), fetched);
});

test("a failed plan load with nothing cached is a failure, not an empty plan", () => {
  assert.equal(todoFailed({ isError: true, data: undefined }), true);
  assert.equal(todoFailed({ isError: true, data: list(1) }), false);
  assert.equal(todoFailed({ isError: false, data: undefined }), false);
});
