import assert from "node:assert/strict";
import { test } from "node:test";

import { virtualizeItems } from "../conversations/conversation-list-model.ts";
import { chat, env, NOW } from "../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../conversations/sidebar-chat-rows.ts";
import type { ChatsLoad } from "../shell/use-workspace-index.ts";
import { deckContent } from "./deck-content-model.ts";
import { shelfItems } from "./deck-shelf-model.ts";
import { deckState } from "./deck-state-model.ts";

const state = (load: ChatsLoad): ChatsLoad | string => load;

test("Deck shows chat loading and failure with retry before empty content", () => {
  let emptyRenders = 0;
  const empty = (): string => {
    emptyRenders += 1;
    return "Nothing live";
  };
  const failed: ChatsLoad = { kind: "failed", message: "offline", retry() {} };

  assert.deepEqual(deckContent("chats", { kind: "pending" }, state, empty), { kind: "pending" });
  assert.equal(deckContent("chats", failed, state, empty), failed);
  assert.equal(emptyRenders, 0);
  assert.equal(deckContent("chats", { kind: "ready" }, state, empty), "Nothing live");
  assert.equal(emptyRenders, 1);
  assert.equal(deckContent("settings", { kind: "ready" }, state, empty), null);
  assert.equal(emptyRenders, 1);
});

test("Shelf reuses list virtualization only past 150 rows", () => {
  const rows = summaryRows(
    env({
      chats: Array.from({ length: 151 }, (_, index) =>
        chat(String(index), null, new Date(NOW).toISOString()),
      ),
    }),
    NOW,
  );
  const small = shelfItems(rows.slice(0, 150));
  const large = shelfItems(rows);

  assert.equal(small.length, 150);
  assert.equal(virtualizeItems(small.length), false);
  assert.equal(virtualizeItems(large.length), true);
  assert.equal(large.length, 151);
  assert.deepEqual(
    large.map((item) => item.key),
    rows.map((row) => `${row.envKey}:${row.id}`),
  );
  assert.ok(large.every((item) => item.kind === "row" && !item.nested));
});

test("a hidden Deck skips chat mapping and sorting", () => {
  const index = {
    get envs(): never {
      throw new Error("mapped hidden Deck");
    },
  };
  const slots: string[] = [];

  Object.defineProperty(slots, "indexOf", {
    get() {
      throw new Error("sorted hidden Deck");
    },
  });
  assert.equal(deckState(index, slots, NOW, new Map(), false), null);
});
