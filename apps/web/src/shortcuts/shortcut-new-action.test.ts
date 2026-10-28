import assert from "node:assert/strict";
import { test } from "node:test";

import { ACTIONS } from "./shortcut-actions.ts";
import { SHORTCUTS_KEY } from "./shortcut-storage.ts";
import { loadBindings, saveBinding } from "./shortcut-store.ts";

const ENV = { platform: "mac", desktopApp: true } as const;

test("a legacy shortcut survives an upgrade collision without known actions", () => {
  const saved = JSON.stringify({ "find.chat": "Mod+Shift+D" });
  const storage = { getItem: () => saved, setItem() {}, removeItem() {} };
  const loaded = loadBindings(storage, ENV);

  assert.equal(loaded.bindings.get("find.chat")?.key, "D");
  assert.equal(loaded.bindings.get("deck.wall"), null);
  assert.ok(loaded.problems.some((problem) => problem.id === "deck.wall"));
  assert.ok(!loaded.problems.some((problem) => problem.id === "find.chat"));
});

test("a newly introduced default never displaces an existing saved shortcut", () => {
  const saved = JSON.stringify({
    bindings: { "find.chat": "Mod+Shift+D" },
    knownActions: ACTIONS.filter((action) => action.id !== "deck.wall").map((action) => action.id),
  });
  const storage = { getItem: () => saved, setItem() {}, removeItem() {} };
  const loaded = loadBindings(storage, ENV);

  assert.equal(loaded.bindings.get("find.chat")?.key, "D");
  assert.equal(loaded.bindings.get("deck.wall"), null);
  assert.ok(loaded.problems.some((problem) => problem.id === "deck.wall"));
});

test("saving a shortcut records the actions known to this version", () => {
  const values = new Map<string, string>();
  const storage = {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
    removeItem: (key: string) => void values.delete(key),
  };

  assert.equal(saveBinding(storage, "find.chat", "Mod+G", ENV).ok, true);

  const saved = JSON.parse(values.get(SHORTCUTS_KEY) ?? "{}");

  assert.deepEqual(
    saved.knownActions,
    ACTIONS.map((action) => action.id),
  );
});

test("another edit preserves a new action's unassigned state on the next load", () => {
  let raw: string | null = JSON.stringify({
    bindings: { "find.chat": "Mod+Shift+D" },
    knownActions: ACTIONS.filter((action) => action.id !== "deck.wall").map((action) => action.id),
  });
  const storage = {
    getItem: () => raw,
    setItem: (_key: string, value: string) => {
      raw = value;
    },
    removeItem: () => {
      raw = null;
    },
  };

  assert.equal(saveBinding(storage, "panel.details", "Mod+G", ENV).ok, true);

  const loaded = loadBindings(storage, ENV);

  assert.equal(loaded.bindings.get("deck.wall"), null);
  assert.equal(loaded.bindings.get("find.chat")?.key, "D");
});
