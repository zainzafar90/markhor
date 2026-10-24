import assert from "node:assert/strict";
import { test } from "node:test";

import {
  cycleRecent,
  readChatShortcut,
  rememberRecent,
  sidebarTarget,
  type ChatKey,
} from "./chat-shortcuts.ts";

function key(partial: Partial<ChatKey>): ChatKey {
  return {
    key: "",
    code: "",
    metaKey: false,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    ...partial,
  };
}

test("⌘1–⌘9 on Mac and Ctrl+1–9 elsewhere pick the nth chat", () => {
  assert.deepEqual(readChatShortcut(key({ key: "1", code: "Digit1", metaKey: true }), true), {
    kind: "nth",
    index: 0,
  });
  assert.deepEqual(readChatShortcut(key({ key: "9", code: "Digit9", ctrlKey: true }), false), {
    kind: "nth",
    index: 8,
  });
  assert.equal(readChatShortcut(key({ key: "0", code: "Digit0", metaKey: true }), true), null);
  assert.equal(readChatShortcut(key({ key: "1", code: "Digit1", ctrlKey: true }), true), null);
  assert.equal(readChatShortcut(key({ key: "1", code: "Digit1" }), true), null);
  assert.equal(
    readChatShortcut(key({ key: "!", code: "Digit1", metaKey: true, shiftKey: true }), true),
    null,
  );
});

test("the digit comes from the physical key, so other layouts work", () => {
  assert.deepEqual(readChatShortcut(key({ key: "&", code: "Digit1", metaKey: true }), true), {
    kind: "nth",
    index: 0,
  });
});

test("Ctrl+Tab and Ctrl+Shift+Tab cycle recent chats on every platform", () => {
  for (const isMac of [true, false]) {
    assert.deepEqual(readChatShortcut(key({ key: "Tab", ctrlKey: true }), isMac), {
      kind: "recent",
      step: 1,
    });
    assert.deepEqual(readChatShortcut(key({ key: "Tab", ctrlKey: true, shiftKey: true }), isMac), {
      kind: "recent",
      step: -1,
    });
  }

  assert.equal(readChatShortcut(key({ key: "Tab" }), true), null);
  assert.equal(readChatShortcut(key({ key: "Tab", ctrlKey: true, altKey: true }), true), null);
});

test("⌘↑ and ⌘↓ move to the previous or next chat", () => {
  assert.deepEqual(readChatShortcut(key({ key: "ArrowUp", metaKey: true }), true), {
    kind: "adjacent",
    step: -1,
  });
  assert.deepEqual(readChatShortcut(key({ key: "ArrowDown", ctrlKey: true }), false), {
    kind: "adjacent",
    step: 1,
  });
  assert.equal(readChatShortcut(key({ key: "ArrowDown" }), true), null);
});

test("sidebar targets clamp at the ends and start from an edge", () => {
  const chats = ["a", "b", "c"];

  assert.equal(sidebarTarget({ kind: "nth", index: 1 }, chats, "a"), "b");
  assert.equal(sidebarTarget({ kind: "nth", index: 5 }, chats, "a"), null);
  assert.equal(sidebarTarget({ kind: "adjacent", step: 1 }, chats, "b"), "c");
  assert.equal(sidebarTarget({ kind: "adjacent", step: -1 }, chats, "b"), "a");
  assert.equal(sidebarTarget({ kind: "adjacent", step: 1 }, chats, "c"), "c");
  assert.equal(sidebarTarget({ kind: "adjacent", step: -1 }, chats, "a"), "a");
  assert.equal(sidebarTarget({ kind: "adjacent", step: 1 }, chats, null), "a");
  assert.equal(sidebarTarget({ kind: "adjacent", step: -1 }, chats, "gone"), "c");
  assert.equal(sidebarTarget({ kind: "adjacent", step: 1 }, [], null), null);
});

test("recent chats stay most recent first and cycling wraps", () => {
  assert.deepEqual(rememberRecent(["b", "a", "c"], "a"), ["a", "b", "c"]);
  assert.deepEqual(rememberRecent([], "a"), ["a"]);
  assert.equal(cycleRecent(3, 0, 1), 1);
  assert.equal(cycleRecent(3, 2, 1), 0);
  assert.equal(cycleRecent(3, 0, -1), 2);
  assert.equal(cycleRecent(0, 0, 1), 0);
});
