import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { matchesAction } from "../shortcuts/shortcut-match.ts";
import { actionItems } from "./palette-actions.ts";

function key(mods: Partial<KeyboardEvent>) {
  return { key: "k", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false, ...mods };
}

test("⌘K opens on Mac, Ctrl+K elsewhere, never both", () => {
  const mac = defaultBindings("mac");
  const other = defaultBindings("other");

  assert.equal(matchesAction(key({ metaKey: true }), "palette.open", mac), true);
  assert.equal(matchesAction(key({ ctrlKey: true }), "palette.open", mac), false);
  assert.equal(matchesAction(key({ ctrlKey: true, key: "K" }), "palette.open", other), true);
  assert.equal(matchesAction(key({ metaKey: true }), "palette.open", other), false);
  assert.equal(matchesAction(key({ ctrlKey: true, shiftKey: true }), "palette.open", other), false);
});

test("a rebound palette key opens the palette and the old key no longer does", () => {
  const moved = rebound("mac", "palette.open", "Mod+P");

  assert.equal(matchesAction(key({ metaKey: true, key: "p" }), "palette.open", moved), true);
  assert.equal(matchesAction(key({ metaKey: true }), "palette.open", moved), false);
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
