import assert from "node:assert/strict";
import { test } from "node:test";

import { DRAFT_PREFIX } from "../composer/composer-draft.ts";
import { restoreStorageKey } from "../composer/stash/stash-restore-storage.ts";
import { draftKey, type Draft, type DraftPort } from "../file-editor/file-editor-draft.ts";
import { REPLY_COMMENTS_PREFIX } from "../reply-comments/reply-comment-store.ts";
import type { SnapshotMeta, SnapshotPort } from "../sync/snapshot-cache.ts";
import { memoryStorage } from "../send/send-record.ts";
import type { IdbAccess } from "../ui/browser-idb-open.ts";
import { forgetServerData, type ForgetStores } from "./forget-server-data.ts";

const MAC = "https://mac:7420";
const MAC_CHAT = "01920000-0000-7000-8000-00000000a001";
const VPS_CHAT = "01920000-0000-7000-8000-00000000b001";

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

function fakeDrafts(keys: string[]): DraftPort & { held: Set<string> } {
  const held = new Set(keys);
  const draft: Draft = { text: "x", baseHash: "h", savedAt: 1 };

  return {
    held,
    keys: () => Promise.resolve([...held]),
    read: () => Promise.resolve(draft),
    write: () => Promise.resolve(),
    remove(key) {
      held.delete(key);
      return Promise.resolve();
    },
  };
}

const ABSENT: IdbAccess<never> = { kind: "absent" };

function stores(overrides: Partial<ForgetStores> = {}): ForgetStores {
  return {
    storage: memoryStorage(),
    snapshots: ABSENT,
    drafts: ABSENT,
    chats: [],
    ...overrides,
  };
}

function open<P>(port: P): IdbAccess<P> {
  return { kind: "open", port };
}

test("forgetting a server clears its drafts and cached chats but not another server's", async () => {
  const storage = memoryStorage();
  const port = fakePort([
    meta("https://mac:7420|abc", "chat-1"),
    meta("https://mac:7420|def", "chat-2"),
    meta("https://mac:74200|abc", "chat-3"),
    meta("https://vps:7420|abc", "chat-4"),
  ]);

  storage.setItem("https://mac:7420|markhor.send.v1:e:c", "draft");
  storage.setItem("https://mac:74200|markhor.send.v1:e:c", "other port");
  storage.setItem("markhor.token", "this page's own token");

  const result = await forgetServerData(MAC, stores({ storage, snapshots: open(port) }));

  assert.deepEqual(result, { kind: "forgotten" });
  assert.deepEqual([...storage.items.keys()].toSorted(), [
    "https://mac:74200|markhor.send.v1:e:c",
    "markhor.token",
  ]);
  assert.deepEqual(port.left(), ["https://mac:74200|abc|chat-3", "https://vps:7420|abc|chat-4"]);
});

test("a browser without a chat cache still forgets the stored drafts", async () => {
  const storage = memoryStorage();

  storage.setItem("https://mac:7420|markhor.send.v1:e:c", "draft");

  const result = await forgetServerData(MAC, stores({ storage, snapshots: ABSENT }));

  assert.deepEqual(result, { kind: "forgotten" });
  assert.equal(storage.length, 0);
});

test("a failing chat cache is reported, so the confirm can say what stayed behind", async () => {
  const port = fakePort([meta("https://mac:7420|abc", "chat-1")]);

  port.readMeta = () => Promise.reject(new Error("db closed"));

  const result = await forgetServerData(MAC, stores({ snapshots: open(port) }));

  assert.deepEqual(result, { kind: "partial", reason: "db closed" });
});

test("a chat cache that is blocked is not reported as cleared", async () => {
  const result = await forgetServerData(
    MAC,
    stores({ snapshots: { kind: "blocked", reason: "open timed out" } }),
  );

  assert.deepEqual(result, { kind: "partial", reason: "open timed out" });
});

test("composer drafts, comments and receipts of the server's chats go; another server's stay", async () => {
  const storage = memoryStorage();
  const port = fakePort([meta("https://mac:7420|abc", MAC_CHAT)]);
  const stash = "01920000-0000-7000-8000-00000000c001";

  storage.setItem(`${DRAFT_PREFIX}${MAC_CHAT}`, "mac draft");
  storage.setItem(`${DRAFT_PREFIX}${VPS_CHAT}`, "vps draft");
  storage.setItem(`${REPLY_COMMENTS_PREFIX}${MAC_CHAT}`, "[]");
  storage.setItem(restoreStorageKey(MAC, MAC_CHAT, stash), "{}");
  storage.setItem(restoreStorageKey("https://vps:7420", VPS_CHAT, stash), "{}");

  const result = await forgetServerData(MAC, stores({ storage, snapshots: open(port) }));

  assert.deepEqual(result, { kind: "forgotten" });
  assert.deepEqual([...storage.items.keys()].toSorted(), [
    `${DRAFT_PREFIX}${VPS_CHAT}`,
    restoreStorageKey("https://vps:7420", VPS_CHAT, stash),
  ]);
});

test("chats the app listed for the server count even with no cached copy", async () => {
  const storage = memoryStorage();

  storage.setItem(`${DRAFT_PREFIX}${MAC_CHAT}`, "mac draft");

  await forgetServerData(MAC, stores({ storage, chats: [MAC_CHAT] }));

  assert.equal(storage.length, 0);
});

test("unsaved file-editor text of the server goes; another server's stays", async () => {
  const drafts = fakeDrafts([
    draftKey(MAC, MAC_CHAT, "a.ts"),
    draftKey("https://vps:7420", VPS_CHAT, "a.ts"),
    "not a draft key",
  ]);

  const result = await forgetServerData(MAC, stores({ drafts: open(drafts) }));

  assert.deepEqual(result, { kind: "forgotten" });
  assert.deepEqual([...drafts.held].toSorted(), [
    draftKey("https://vps:7420", VPS_CHAT, "a.ts"),
    "not a draft key",
  ]);
});

test("blocked file-editor storage is reported, not skipped", async () => {
  const result = await forgetServerData(
    MAC,
    stores({ drafts: { kind: "blocked", reason: "denied" } }),
  );

  assert.deepEqual(result, { kind: "partial", reason: "denied" });
});

test("a refused key removal is reported and the rest still go", async () => {
  const storage = memoryStorage();
  const removeItem = storage.removeItem.bind(storage);

  storage.setItem("https://mac:7420|a", "1");
  storage.setItem("https://mac:7420|b", "2");
  storage.removeItem = (key) => {
    if (key.endsWith("|a")) {
      throw new Error("storage refused");
    }

    removeItem(key);
  };

  const result = await forgetServerData(MAC, stores({ storage }));

  assert.deepEqual(result, { kind: "partial", reason: "storage refused" });
  assert.deepEqual([...storage.items.keys()], ["https://mac:7420|a"]);
});
