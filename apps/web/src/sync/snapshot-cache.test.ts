import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage, type BlockPage } from "../contract/block-contract.ts";
import {
  createSnapshotCache,
  snapshotScope,
  type SnapshotMeta,
  type SnapshotPort,
} from "./snapshot-cache.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const page = readBlockPage(JSON.parse(readFileSync(new URL("block-page.json", FIXTURES), "utf8")));

type FakePort = SnapshotPort & { pages: Map<string, unknown>; meta: Map<string, SnapshotMeta> };

function fakePort(): FakePort {
  const pages = new Map<string, unknown>();
  const meta = new Map<string, SnapshotMeta>();

  return {
    pages,
    meta,
    readPage: async (key) => structuredClone(pages.get(key)),
    readMeta: async () => [...meta.values()],
    async write(entry, value) {
      pages.set(entry.key, structuredClone(value));
      meta.set(entry.key, entry);
    },
    async remove(keys) {
      keys.forEach((key) => {
        pages.delete(key);
        meta.delete(key);
      });
    },
    async clear() {
      pages.clear();
      meta.clear();
    },
  };
}

function cacheFor(port: SnapshotPort | null, token: { value: string | null }) {
  let clock = 0;

  return createSnapshotCache({
    port: Promise.resolve(port),
    now: () => (clock += 1),
    scope: () =>
      token.value === null ? null : snapshotScope("http://127.0.0.1:7420", token.value),
  });
}

function withGeneration(generation: number): BlockPage {
  return { ...page, journal_generation: generation };
}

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
