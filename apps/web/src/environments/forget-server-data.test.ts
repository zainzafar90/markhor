import assert from "node:assert/strict";
import { test } from "node:test";

import type { SnapshotMeta, SnapshotPort } from "../sync/snapshot-cache.ts";
import { memoryStorage } from "../send/send-record.ts";
import { forgetServerData } from "./forget-server-data.ts";

function meta(scope: string, id: string): SnapshotMeta {
  return { key: `${scope}|${id}`, scope, environmentId: "e", generation: 1, savedAt: 1 };
}

function fakePort(all: SnapshotMeta[]): SnapshotPort & { left(): string[] } {
  return {
    readPage: () => Promise.resolve(undefined),
    readMeta: () => Promise.resolve([...all]),
    write: () => Promise.resolve(),
    remove(keys) {
      all.splice(0, all.length, ...all.filter((each) => !keys.includes(each.key)));
      return Promise.resolve();
    },
    clear() {
      all.length = 0;
      return Promise.resolve();
    },
    left: () => all.map((each) => each.key),
  };
}

test("forgetting a server clears its drafts and cached chats but not another server's", async () => {
  const storage = memoryStorage();
  const port = fakePort([
    meta("https://mac:7420|abc", "chat-1"),
    meta("https://mac:7420|def", "chat-2"),
    meta("https://mac:74200|abc", "chat-3"),
    meta("https://vps:7420|abc", "chat-4"),
  ]);

  storage.setItem("https://mac:7420|zenro.send.v1:e:c", "draft");
  storage.setItem("https://mac:74200|zenro.send.v1:e:c", "other port");
  storage.setItem("zenro.token", "this page's own token");

  const result = await forgetServerData("https://mac:7420", { storage, snapshots: port });

  assert.deepEqual(result, { kind: "forgotten" });
  assert.deepEqual([...storage.items.keys()].toSorted(), [
    "https://mac:74200|zenro.send.v1:e:c",
    "zenro.token",
  ]);
  assert.deepEqual(port.left(), ["https://mac:74200|abc|chat-3", "https://vps:7420|abc|chat-4"]);
});

test("a browser without a chat cache still forgets the stored drafts", async () => {
  const storage = memoryStorage();

  storage.setItem("https://mac:7420|zenro.send.v1:e:c", "draft");

  const result = await forgetServerData("https://mac:7420", { storage, snapshots: null });

  assert.deepEqual(result, { kind: "forgotten" });
  assert.equal(storage.length, 0);
});

test("a failing chat cache is reported, so the confirm can say what stayed behind", async () => {
  const storage = memoryStorage();
  const port = fakePort([meta("https://mac:7420|abc", "chat-1")]);

  port.readMeta = () => Promise.reject(new Error("db closed"));

  const result = await forgetServerData("https://mac:7420", { storage, snapshots: port });

  assert.deepEqual(result, { kind: "partial", reason: "db closed" });
});
