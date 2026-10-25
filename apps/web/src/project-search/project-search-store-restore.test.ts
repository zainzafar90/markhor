import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeSource, input, ok, results, wait } from "./project-search-store-fake.ts";
import { createProjectSearchStore } from "./project-search-store.ts";

test("a blank or too-long query sends nothing and cancels what was running", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  store.setInput(input("   "));
  assert.equal(calls[0]?.signal?.aborted, true);
  assert.equal(store.view().status.kind, "idle");
  assert.equal(store.view().results, null);
  store.setInput(input("a".repeat(257)));
  await wait(30);
  assert.equal(store.view().status.kind, "problem");
  assert.equal(calls.length, 1);
  store.stop();
});

test("short queries use the long pause the source asks for", async () => {
  const { calls, source } = fakeSource({ settleMs: 80 });
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("a"));
  await wait(30);
  assert.equal(calls.length, 0);
  await wait(80);
  assert.equal(calls.length, 1);
  store.stop();
});

test("reopening with a saved query shows its results and refreshes at once", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat", {
    input: input("one"),
    results: results("one"),
  });

  assert.equal(store.view().results?.query, "one");
  assert.equal(calls.length, 0);
  store.start();
  assert.equal(calls.length, 1);
  assert.deepEqual(store.view().status, { kind: "searching", slow: false });
  store.stop();
});

test("typing back to the answered query restores its status without a new request", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  calls[0]?.answer(ok("one"));
  await wait(5);
  store.setInput(input("onex"));
  store.setInput(input("one"));
  await wait(30);
  assert.equal(store.view().status.kind, "ready");
  assert.equal(calls.length, 1);
  store.stop();
});

test("backspacing to an aborted query sends it again", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  store.setInput(input("onex"));
  store.setInput(input("one"));
  await wait(30);
  assert.equal(calls.length, 2);
  assert.equal(calls[0]?.signal?.aborted, true);
  store.stop();
});

test("start after stop sends the restored query again, like StrictMode's second mount", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat", { input: input("one"), results: null });

  store.start();
  store.stop();
  store.start();
  assert.equal(calls.length, 2);
  assert.equal(calls[0]?.signal?.aborted, true);
  assert.equal(calls[1]?.signal?.aborted, false);
  store.stop();
});
