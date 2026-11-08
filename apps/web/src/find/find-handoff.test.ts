import assert from "node:assert/strict";
import { test } from "node:test";

import { queueFindQuery, watchFindQuery } from "./find-handoff.ts";

test("a query queued before the chat mounts is delivered once on watch", () => {
  const got: string[] = [];

  queueFindQuery("chat-a", "needle");

  const stop = watchFindQuery("chat-a", (query) => got.push(query));

  stop();
  watchFindQuery("chat-a", (query) => got.push(query))();

  assert.deepEqual(got, ["needle"]);
});

test("a query queued while the chat is open is delivered live, to that chat only", () => {
  const mine: string[] = [];
  const other: string[] = [];
  const stopMine = watchFindQuery("chat-b", (query) => mine.push(query));
  const stopOther = watchFindQuery("chat-c", (query) => other.push(query));

  queueFindQuery("chat-b", "live");
  stopMine();
  stopOther();

  assert.deepEqual([mine, other], [["live"], []]);
});

test("a blank query queues nothing", () => {
  const got: string[] = [];

  queueFindQuery("chat-d", "   ");
  watchFindQuery("chat-d", (query) => got.push(query))();

  assert.deepEqual(got, []);
});
