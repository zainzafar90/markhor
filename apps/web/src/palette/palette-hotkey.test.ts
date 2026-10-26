import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { actionItems } from "./palette-actions.ts";
import { isPaletteKey } from "./use-palette-hotkey.ts";

function key(mods: Partial<KeyboardEvent>) {
  return { key: "k", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false, ...mods };
}

test("⌘K opens on Mac, Ctrl+K elsewhere, never both", () => {
  const mac = defaultBindings("mac");
  const other = defaultBindings("other");

  assert.equal(isPaletteKey(key({ metaKey: true }), mac), true);
  assert.equal(isPaletteKey(key({ ctrlKey: true }), mac), false);
  assert.equal(isPaletteKey(key({ ctrlKey: true, key: "K" }), other), true);
  assert.equal(isPaletteKey(key({ metaKey: true }), other), false);
  assert.equal(isPaletteKey(key({ ctrlKey: true, shiftKey: true }), other), false);
});

test("a rebound palette key opens the palette and the old key no longer does", () => {
  const moved = rebound("mac", "palette.open", "Mod+P");

  assert.equal(isPaletteKey(key({ metaKey: true, key: "p" }), moved), true);
  assert.equal(isPaletteKey(key({ metaKey: true }), moved), false);
});

test("the palette rows show the keys they are given, so a rebind shows in them", () => {
  const rows = actionItems({
    hasProjects: true,
    panel: "closed",
    newChatKeys: "⌥N",
    projectSearchKeys: "⌥⇧F",
    chat: { envKey: "e", conversationId: "c", projectId: null },
  });

  assert.equal(rows.find((row) => row.key === "action:new-chat")?.detail, "⌥N");
  assert.equal(rows.find((row) => row.key === "action:project-search")?.detail, "⌥⇧F");
});
