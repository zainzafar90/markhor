import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "./shortcut-actions.ts";
import { hintOf, withHint } from "./shortcut-hint.ts";
import { rebound } from "./shortcut-fixture.ts";

test("the palette hint on a mac names the command key and says Meta to assistive tech", () => {
  assert.deepEqual(hintOf(defaultBindings("mac"), "palette.open", "mac"), {
    cap: "⌘K",
    aria: "Meta+K",
  });
});

test("the palette hint elsewhere says Ctrl for the eye and Control to assistive tech", () => {
  assert.deepEqual(hintOf(defaultBindings("other"), "palette.open", "other"), {
    cap: "Ctrl+K",
    aria: "Control+K",
  });
});

test("the send-now hint spells Enter out where there is no return symbol", () => {
  assert.equal(hintOf(defaultBindings("mac"), "composer.flip", "mac")?.cap, "⌘↵");
  assert.equal(hintOf(defaultBindings("other"), "composer.flip", "other")?.cap, "Ctrl+Enter");
  assert.equal(hintOf(defaultBindings("other"), "composer.flip", "other")?.aria, "Control+Enter");
});

test("a project search hint lists every modifier", () => {
  assert.deepEqual(hintOf(defaultBindings("mac"), "search.project", "mac"), {
    cap: "⇧⌘F",
    aria: "Shift+Meta+F",
  });
  assert.equal(hintOf(defaultBindings("other"), "search.project", "other")?.cap, "Ctrl+Shift+F");
});

test("a rebound action shows its new keys, not the default", () => {
  const moved = rebound("mac", "find.chat", "Mod+Alt+G");

  assert.deepEqual(hintOf(moved, "find.chat", "mac"), { cap: "⌥⌘G", aria: "Alt+Meta+G" });
});

test("a tooltip names the keys in brackets, and only when the action has some", () => {
  const hint = hintOf(defaultBindings("mac"), "find.chat", "mac");

  assert.equal(withHint("Find in chat", hint), "Find in chat (⌘F)");
  assert.equal(withHint("Find in chat", null), "Find in chat");
});

test("an unassigned action has no hint, so no tooltip or aria claims a key", () => {
  assert.equal(hintOf(rebound("mac", "find.chat", null), "find.chat", "mac"), null);
});
