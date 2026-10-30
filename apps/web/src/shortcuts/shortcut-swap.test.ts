import assert from "node:assert/strict";
import { test } from "node:test";

import type { ActionId, Bindings } from "./shortcut-actions.ts";
import { serializeCombo } from "./shortcut-combo.ts";
import type { ShortcutStorage } from "./shortcut-storage.ts";
import { loadBindings, resetAllBindings, saveBinding } from "./shortcut-store.ts";
import { swapBinding } from "./shortcut-swap.ts";

const ENV = { platform: "mac", desktopApp: true } as const;

type Memory = ShortcutStorage & { writes: number; data: Map<string, string> };

function memory(initial?: string): Memory {
  const data = new Map<string, string>();

  if (initial !== undefined) {
    data.set("markhor.shortcuts", initial);
  }

  const store: Memory = {
    data,
    writes: 0,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => {
      store.writes += 1;
      data.set(key, value);
    },
    removeItem: (key) => void data.delete(key),
  };

  return store;
}

function textIn(bindings: Bindings, id: ActionId): string | null | undefined {
  const combo = bindings.get(id);

  return combo === undefined ? undefined : combo && serializeCombo(combo, "mac");
}

function textOf(storage: Memory, id: ActionId): string | null | undefined {
  return textIn(loadBindings(storage, ENV).bindings, id);
}

test("swap gives the old owner this action's previous key, in one save", () => {
  const storage = memory();
  const result = swapBinding(storage, "dictation.hold", "Mod+K", ENV);

  assert.deepEqual(result, { ok: true });
  assert.equal(textOf(storage, "dictation.hold"), "Mod+K");
  assert.equal(textOf(storage, "palette.open"), "Mod+Shift+Space");
  assert.equal(storage.writes, 1);
});

test("swap with an unassigned action leaves the old owner unassigned", () => {
  const storage = memory(JSON.stringify({ "dictation.hold": null }));
  const result = swapBinding(storage, "dictation.hold", "Mod+K", ENV);

  assert.deepEqual(result, { ok: true });
  assert.equal(textOf(storage, "palette.open"), null);
});

test("swap is refused, and nothing is saved, when the old owner cannot take the key", () => {
  const storage = memory();
  const result = swapBinding(storage, "composer.flip", "Mod+K", ENV);

  assert.equal(result.ok, false);
  assert.equal(storage.writes, 0);
  assert.equal(textOf(storage, "palette.open"), "Mod+K");
  assert.equal(textOf(storage, "composer.flip"), "Mod+Enter");
});

test("swap with a key nobody owns is not a swap", () => {
  const storage = memory();
  const result = swapBinding(storage, "dictation.hold", "Mod+Alt+D", ENV);

  assert.deepEqual(result, { ok: false, reason: "No other action uses this key" });
  assert.equal(storage.writes, 0);
});

test("a refused save names the action that owns the key so the page can offer a swap", () => {
  const result = saveBinding(memory(), "dictation.hold", "Mod+K", ENV);

  assert.deepEqual(result, {
    ok: false,
    reason: "⌘K is used by Command palette",
    by: "palette.open",
  });
});

test("reset all clears only the shortcut bindings, not other settings", () => {
  const storage = memory(JSON.stringify({ "find.chat": "Mod+G" }));

  storage.setItem("markhor.theme", "dark");

  const result = resetAllBindings(storage);

  assert.deepEqual(result, { ok: true });
  assert.equal(storage.getItem("markhor.theme"), "dark");
  assert.equal(textOf(storage, "find.chat"), "Mod+F");
});

test("reset all on a browser that will not write says so", () => {
  const broken: ShortcutStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("blocked");
    },
    removeItem: () => {
      throw new Error("blocked");
    },
  };

  assert.deepEqual(resetAllBindings(broken), {
    ok: false,
    reason: "This browser would not save the shortcut",
  });
  assert.deepEqual(resetAllBindings(null), {
    ok: false,
    reason: "Shortcuts cannot be saved here",
  });
});

test("swap is refused when another action also holds the key", () => {
  const storage = memory();
  const result = swapBinding(storage, "chat.new", "Mod+S", ENV);

  assert.equal(result.ok, false);
  assert.equal(storage.writes, 0);
  assert.equal(textOf(storage, "editor.save"), "Mod+S");
});
