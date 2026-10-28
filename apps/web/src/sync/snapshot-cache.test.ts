import assert from "node:assert/strict";
import { test } from "node:test";

import type { SnapshotPort } from "./snapshot-cache.ts";
import { cacheFor, fakePort, page, withGeneration } from "./snapshot-test-kit.ts";

test("a saved page reads back for the same server and token only", async () => {
  const port = fakePort();
  const token: { value: string | null } = { value: "token-a" };
  const cache = cacheFor(port, token);

  await cache.save("chat-1", page);
  assert.deepEqual(await cache.read("chat-1"), page);
  assert.equal(await cache.read("chat-2"), null);

  token.value = "token-b";
  assert.equal(await cache.read("chat-1"), null);

  token.value = null;
  assert.equal(await cache.read("chat-1"), null);
});

test("the token is not stored in the cache", async () => {
  const port = fakePort();
  const cache = cacheFor(port, { value: "secret-token-value" });

  await cache.save("chat-1", page);
  assert.ok([...port.meta.keys()].every((key) => !key.includes("secret-token-value")));
});

test("only the 5 most recently saved chats are kept", async () => {
  const port = fakePort();
  const cache = cacheFor(port, { value: "token" });

  for (let index = 1; index <= 7; index += 1) {
    await cache.save(`chat-${index}`, page);
  }

  assert.equal(port.pages.size, 5);
  assert.equal(await cache.read("chat-1"), null);
  assert.equal(await cache.read("chat-2"), null);
  assert.deepEqual(await cache.read("chat-7"), page);
});

test("saving under a new token drops the old token's snapshots", async () => {
  const port = fakePort();
  const token: { value: string | null } = { value: "old" };
  const cache = cacheFor(port, token);

  await cache.save("chat-1", page);
  token.value = "new";
  await cache.save("chat-2", page);

  assert.equal(port.pages.size, 1);
});

test("a journal generation mismatch drops the snapshot", async () => {
  const port = fakePort();
  const cache = cacheFor(port, { value: "token" });

  await cache.save("chat-1", withGeneration(1));
  await cache.save("chat-2", withGeneration(2));
  await cache.retain(page.environment_id, 2);

  assert.equal(await cache.read("chat-1"), null);
  assert.equal((await cache.read("chat-2"))?.journal_generation, 2);

  await cache.retain("01920000-0000-7000-8000-00000000e999", 2);
  assert.equal(await cache.read("chat-2"), null);
});

test("clearing the token's cache drops everything", async () => {
  const port = fakePort();
  const cache = cacheFor(port, { value: "token" });

  await cache.save("chat-1", page);
  await cache.clear();
  assert.equal(port.pages.size, 0);
  assert.equal(await cache.read("chat-1"), null);
});

test("an unreadable stored page is dropped, not shown", async () => {
  const port = fakePort();
  const cache = cacheFor(port, { value: "token" });

  await cache.save("chat-1", page);

  const [key] = [...port.pages.keys()];

  port.pages.set(key ?? "", { blocks: "not a page" });
  assert.equal(await cache.read("chat-1"), null);
  await cache.save("chat-2", page);
  assert.equal(port.pages.has(key ?? ""), false);
});

test("without IndexedDB the cache falls back to nothing", async () => {
  const cache = cacheFor(null, { value: "token" });

  await cache.save("chat-1", page);
  await cache.retain(page.environment_id, 1);
  await cache.clear();
  assert.equal(await cache.read("chat-1"), null);
});

test("a failing store logs and falls back instead of throwing", async () => {
  const failing: SnapshotPort = {
    readPage: () => Promise.reject(new Error("quota")),
    readMeta: () => Promise.reject(new Error("quota")),
    write: () => Promise.reject(new Error("quota")),
    remove: () => Promise.reject(new Error("quota")),
    clear: () => Promise.reject(new Error("quota")),
  };
  const cache = cacheFor(failing, { value: "token" });
  const warn = console.warn;

  console.warn = () => {};

  try {
    await cache.save("chat-1", page);
    await cache.clear();
    assert.equal(await cache.read("chat-1"), null);
  } finally {
    console.warn = warn;
  }
});
