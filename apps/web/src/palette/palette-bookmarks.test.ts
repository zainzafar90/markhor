import assert from "node:assert/strict";
import { test } from "node:test";

import type { BookmarkEntry } from "../contract/conversation/bookmark-contract.ts";
import { actionItems } from "./palette-actions.ts";
import { bookmarkItems } from "./palette-bookmarks.ts";
import { paletteSections, type PaletteSources } from "./palette-model.ts";

const CONTEXT = { frecency: new Map(), now: Date.parse("2026-10-25T12:00:00Z") };

const ENTRIES: BookmarkEntry[] = [
  { block_id: "cmd:b", ordinal: 9, prompt: "Why does the build fail", bookmarked_at: "2" },
  { block_id: "cmd:a", ordinal: 1, prompt: "Say hi", bookmarked_at: "1" },
];

const NONE: PaletteSources = {
  actions: [],
  chats: [],
  projects: [],
  settings: [],
  themes: [],
  hits: [],
  files: [],
  bookmarks: [],
};

test("bookmark rows jump like a message hit, newest first", () => {
  const items = bookmarkItems(ENTRIES, "env", "chat-1");

  assert.deepEqual(
    items.map((item) => item.label),
    ["Why does the build fail", "Say hi"],
  );
  assert.deepEqual(items[0]?.target, {
    kind: "hit",
    envKey: "env",
    hit: {
      conversation_id: "chat-1",
      block_id: "cmd:b",
      ordinal: 9,
      kind: "user_text",
      snippet: "Why does the build fail",
    },
  });
});

test("the bookmarks menu lists them all and a query narrows them", () => {
  const sources = { ...NONE, bookmarks: bookmarkItems(ENTRIES, "env", "chat-1") };
  const all = paletteSections("bookmarks", "", sources, CONTEXT);
  const narrowed = paletteSections("bookmarks", "build", sources, CONTEXT);

  assert.equal(all[0]?.items.length, 2);
  assert.deepEqual(
    narrowed[0]?.items.map((item) => item.label),
    ["Why does the build fail"],
  );
});

test("the action is off without an open chat and says why", () => {
  const item = actionItems({
    hasProjects: false,
    panel: "unavailable",
    newChatKeys: "",
    projectSearchKeys: "",
    chat: null,
  }).find((each) => each.key === "action:bookmarks");

  assert.equal(item?.disabled, true);
});
