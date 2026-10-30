import assert from "node:assert/strict";
import { test } from "node:test";

import { restoreStorageKey } from "../composer/stash/stash-restore-storage.ts";
import { DRAFT_PREFIX } from "../composer/composer-draft.ts";
import { fileTreeStorageKey } from "../file-tree/file-tree-expanded.ts";
import { REPLY_COMMENTS_PREFIX } from "../reply-comments/reply-comment-store.ts";
import { unsentRecords } from "../retry-edit/resend-unsent-record.ts";
import { TODO_DISMISSED_PREFIX } from "../todo/todo-dismiss.ts";
import { serverKeys } from "./server-data-keys.ts";

const MAC = "https://mac:7420";
const VPS = "https://vps:7420";
const MAC_CHAT = "01920000-0000-7000-8000-00000000a001";
const VPS_CHAT = "01920000-0000-7000-8000-00000000b001";
const STASH = "01920000-0000-7000-8000-00000000c001";

function keysFor(server: string, chat: string): string[] {
  return [
    `${server}|markhor.send.v1:e:c`,
    `${server}|markhor.steer.v1:c`,
    `${DRAFT_PREFIX}${chat}`,
    `${REPLY_COMMENTS_PREFIX}${chat}`,
    `${TODO_DISMISSED_PREFIX}${chat}`,
    unsentRecords.key(chat, "one"),
    restoreStorageKey(server, chat, STASH),
    fileTreeStorageKey(`${server}:${chat}:`),
  ];
}

test("every record a server's chats leave on the device is named, and no other server's", () => {
  const all = [
    ...keysFor(MAC, MAC_CHAT),
    ...keysFor(VPS, VPS_CHAT),
    "markhor.token",
    "markhor.theme",
  ];

  assert.deepEqual(serverKeys(all, MAC, [MAC_CHAT]).toSorted(), keysFor(MAC, MAC_CHAT).toSorted());
  assert.deepEqual(serverKeys(all, VPS, [VPS_CHAT]).toSorted(), keysFor(VPS, VPS_CHAT).toSorted());
});

test("a chat nobody listed for the server keeps its unscoped records", () => {
  const all = keysFor(MAC, MAC_CHAT);

  assert.deepEqual(
    serverKeys(all, MAC, []).toSorted(),
    all.filter((key) => !key.includes(MAC_CHAT) || key.includes("7420")).toSorted(),
  );
});

test("a port that only starts like another server's is left alone", () => {
  const all = keysFor("https://mac:74200", MAC_CHAT);

  assert.deepEqual(
    serverKeys(all, MAC, []).filter((key) => key.includes("74200")),
    [],
  );
});
