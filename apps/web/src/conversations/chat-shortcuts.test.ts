import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { parseCombo } from "../shortcuts/shortcut-combo.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import {
  cycleRecent,
  readChatShortcut,
  releasesCycle,
  rememberRecent,
  sidebarTarget,
  type ChatKey,
} from "./chat-shortcuts.ts";

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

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
  assert.deepEqual(readChatShortcut(key({ key: "1", code: "Digit1", metaKey: true }), MAC), {
    kind: "nth",
    index: 0,
  });
  assert.deepEqual(readChatShortcut(key({ key: "9", code: "Digit9", ctrlKey: true }), OTHER), {
    kind: "nth",
    index: 8,
  });
  assert.equal(readChatShortcut(key({ key: "0", code: "Digit0", metaKey: true }), MAC), null);
  assert.equal(readChatShortcut(key({ key: "1", code: "Digit1", ctrlKey: true }), MAC), null);
  assert.equal(readChatShortcut(key({ key: "1", code: "Digit1" }), MAC), null);
  assert.equal(
    readChatShortcut(key({ key: "!", code: "Digit1", metaKey: true, shiftKey: true }), MAC),
    null,
  );
});

test("the digit comes from the physical key, so other layouts work", () => {
  assert.deepEqual(readChatShortcut(key({ key: "&", code: "Digit1", metaKey: true }), MAC), {
    kind: "nth",
    index: 0,
  });
});

test("Ctrl+Tab and Ctrl+Shift+Tab cycle recent chats on every platform", () => {
  for (const bindings of [MAC, OTHER]) {
    assert.deepEqual(readChatShortcut(key({ key: "Tab", ctrlKey: true }), bindings), {
      kind: "recent",
      step: 1,
    });
    assert.deepEqual(
      readChatShortcut(key({ key: "Tab", ctrlKey: true, shiftKey: true }), bindings),
      {
        kind: "recent",
        step: -1,
      },
    );
  }

  assert.equal(readChatShortcut(key({ key: "Tab" }), MAC), null);
  assert.equal(readChatShortcut(key({ key: "Tab", ctrlKey: true, altKey: true }), MAC), null);
});

test("⌘↑ and ⌘↓ move to the previous or next chat", () => {
  assert.deepEqual(readChatShortcut(key({ key: "ArrowUp", metaKey: true }), MAC), {
    kind: "adjacent",
    step: -1,
  });
  assert.deepEqual(readChatShortcut(key({ key: "ArrowDown", ctrlKey: true }), OTHER), {
    kind: "adjacent",
    step: 1,
  });
  assert.equal(readChatShortcut(key({ key: "ArrowDown" }), MAC), null);
});

test("a rebound chat jump picks the nth chat and the old key no longer does", () => {
  const moved = rebound("mac", "chat.jump.1", "Mod+Alt+1");

  assert.deepEqual(
    readChatShortcut(key({ key: "¡", code: "Digit1", metaKey: true, altKey: true }), moved),
    {
      kind: "nth",
      index: 0,
    },
  );
  assert.equal(readChatShortcut(key({ key: "1", code: "Digit1", metaKey: true }), moved), null);
});

test("an unassigned chat above key does nothing", () => {
  const none = rebound("mac", "chat.above", null);

  assert.equal(readChatShortcut(key({ key: "ArrowUp", metaKey: true }), none), null);
});

test("a rebound recent key cycles with the new key", () => {
  const moved = rebound("mac", "chat.recent.next", "Alt+J");

  assert.deepEqual(readChatShortcut(key({ key: "j", altKey: true }), moved), {
    kind: "recent",
    step: 1,
  });
});

test("the recent cycle ends when the held modifier of its key comes up", () => {
  const parsed = parseCombo("Ctrl+Tab", "mac");

  assert.ok(parsed.ok);
  assert.equal(releasesCycle("Control", parsed.combo), true);
  assert.equal(releasesCycle("Alt", parsed.combo), false);
  assert.equal(releasesCycle("Tab", parsed.combo), false);
  assert.equal(releasesCycle("Control", null), false);
});

test("a recent key held with Alt ends its cycle when Alt comes up, not Control", () => {
  const parsed = parseCombo("Alt+J", "mac");

  assert.ok(parsed.ok);
  assert.equal(releasesCycle("Alt", parsed.combo), true);
  assert.equal(releasesCycle("Control", parsed.combo), false);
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
