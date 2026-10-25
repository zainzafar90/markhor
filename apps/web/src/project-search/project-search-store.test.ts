import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeSource, input, ok, wait } from "./project-search-store-fake.ts";
import { createProjectSearchStore } from "./project-search-store.ts";

test("typing waits for the pause, then sends one search", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("f"));
  store.setInput(input("fo"));
  store.setInput(input("foo"));
  assert.equal(store.view().status.kind, "waiting");
  assert.equal(calls.length, 0);
  await wait(30);
  assert.equal(calls.length, 1);
  assert.equal(calls[0]?.query.text, "foo");
  store.stop();
});

test("a newer query aborts the older request and the older answer never paints", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  store.setInput(input("two"));
  assert.equal(calls[0]?.signal?.aborted, true);
  await wait(30);
  calls[1]?.answer(ok("two"));
  await wait(5);
  calls[0]?.answer(ok("one"));
  await wait(5);
  assert.equal(store.view().results?.query, "two");
  assert.equal(store.view().status.kind, "ready");
  store.stop();
});

test("an answer that arrives after stop paints nothing and the request is aborted", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  store.stop();
  assert.equal(calls[0]?.signal?.aborted, true);
  calls[0]?.answer(ok("one"));
  await wait(5);
  assert.equal(store.view().results, null);
});

test("the old results stay on screen while the next search runs, then say searching when slow", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  calls[0]?.answer(ok("one"));
  await wait(5);
  store.setInput(input("two"));
  await wait(30);
  assert.equal(store.view().results?.query, "one");
  assert.deepEqual(store.view().status, { kind: "searching", slow: false });
  await wait(60);
  assert.deepEqual(store.view().status, { kind: "searching", slow: true });
  store.stop();
});

test("the same query is not sent twice and a rejected one is not resent until it changes", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("(", { regex: true }));
  await wait(30);
  calls[0]?.answer({
    kind: "rejected",
    status: 400,
    error: { environment_id: null, error: "invalid", message: "invalid regular expression" },
    retryAfterMs: null,
  });
  await wait(5);
  assert.deepEqual(store.view().status, {
    kind: "rejected",
    message: "invalid regular expression",
  });
  store.setInput(input("(", { regex: true }));
  await wait(30);
  assert.equal(calls.length, 1);
  store.setInput(input("()", { regex: true }));
  await wait(30);
  assert.equal(calls.length, 2);
  store.stop();
});

test("a lost connection keeps the last results and says so", async () => {
  const { calls, source } = fakeSource();
  const store = createProjectSearchStore(source, "chat");

  store.setInput(input("one"));
  await wait(30);
  calls[0]?.answer(ok("one"));
  await wait(5);
  store.setInput(input("two"));
  await wait(30);
  calls[1]?.answer({ kind: "unknown", reason: "network error: offline" });
  await wait(5);
  assert.equal(store.view().status.kind, "offline");
  assert.equal(store.view().results?.query, "one");
  store.stop();
});
