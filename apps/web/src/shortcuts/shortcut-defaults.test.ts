import assert from "node:assert/strict";
import { test } from "node:test";

import { ACTIONS, defaultBindings, scopesOverlap, type ActionId } from "./shortcut-actions.ts";
import { sameCombo, type Platform } from "./shortcut-combo.ts";
import { comboLabel } from "./shortcut-label.ts";

/* the keys the hard-coded handlers answered to before the registry */
const TODAY: ReadonlyArray<readonly [ActionId, string, string]> = [
  ["chat.new", "⌘N", "Ctrl+N"],
  ["palette.open", "⌘K", "Ctrl+K"],
  ["find.chat", "⌘F", "Ctrl+F"],
  ["search.project", "⇧⌘F", "Ctrl+Shift+F"],
  ["chat.jump.1", "⌘1", "Ctrl+1"],
  ["chat.jump.5", "⌘5", "Ctrl+5"],
  ["chat.jump.9", "⌘9", "Ctrl+9"],
  ["chat.above", "⌘↑", "Ctrl+↑"],
  ["chat.below", "⌘↓", "Ctrl+↓"],
  ["chat.next-up", "⌘J", "Ctrl+J"],
  ["chat.recent.next", "⌃Tab", "Ctrl+Tab"],
  ["chat.recent.previous", "⌃⇧Tab", "Ctrl+Shift+Tab"],
  ["composer.flip", "⌘↵", "Ctrl+Enter"],
  ["composer.stash", "⌘S", "Ctrl+S"],
  ["editor.save", "⌘S", "Ctrl+S"],
  ["dictation.hold", "⇧⌘Space", "Ctrl+Shift+Space"],
  ["voice.mode", "⇧⌘U", "Ctrl+Shift+U"],
  ["panel.details", "⌘I", "Ctrl+I"],
  ["usage.island", "⌘U", "Ctrl+U"],
  ["deck.wall", "⇧⌘D", "Ctrl+Shift+D"],
];

function labelOf(id: ActionId, platform: Platform): string | undefined {
  const combo = defaultBindings(platform).get(id);

  return combo ? comboLabel(combo, platform) : undefined;
}

test("every default binding is the key the app answered to before the editor", () => {
  for (const [id, mac, other] of TODAY) {
    assert.equal(labelOf(id, "mac"), mac, `${id} on a mac`);
    assert.equal(labelOf(id, "other"), other, `${id} elsewhere`);
  }
});

test("every action has a default, so nothing starts unassigned", () => {
  for (const action of ACTIONS) {
    assert.ok(defaultBindings("mac").get(action.id), `${action.id} on a mac`);
    assert.ok(defaultBindings("other").get(action.id), `${action.id} elsewhere`);
  }
});

test("no two defaults in overlapping scopes share a key", () => {
  for (const platform of ["mac", "other"] as const) {
    const bindings = defaultBindings(platform);

    for (const [index, first] of ACTIONS.entries()) {
      for (const second of ACTIONS.slice(index + 1)) {
        const a = bindings.get(first.id);
        const b = bindings.get(second.id);
        const clash = a && b && scopesOverlap(first.scope, second.scope) && sameCombo(a, b);

        assert.ok(!clash, `${first.id} and ${second.id} on ${platform}`);
      }
    }
  }
});
