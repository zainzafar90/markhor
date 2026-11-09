import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings, pairable, secondSlot, type SlotId } from "./shortcut-actions.ts";
import { checkCollision } from "./shortcut-collision.ts";
import { parseCombo, serializeCombo } from "./shortcut-combo.ts";
import { combosOf, matchesAction, type MatchEvent } from "./shortcut-match.ts";
import { loadBindings, saveBinding } from "./shortcut-store.ts";
import { readSaved, writeSaved } from "./shortcut-storage.ts";

const MAC = { platform: "mac", desktopApp: true } as const;
const NONE = { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false };
const FLIP = secondSlot("composer.flip");
const FIND = secondSlot("find.chat");

function memory(initial?: string): Pick<Storage, "getItem" | "setItem" | "removeItem"> {
  const data = new Map<string, string>();

  if (initial !== undefined) {
    data.set("markhor.shortcuts", initial);
  }

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

function press(patch: Partial<MatchEvent> & { key: string }): MatchEvent {
  return { ...NONE, ...patch };
}

function textOf(bindings: ReturnType<typeof defaultBindings>, slot: SlotId): string | null {
  const combo = bindings.get(slot) ?? null;

  return combo && serializeCombo(combo, "mac");
}

test("flip holds Mod+Enter and Ctrl+Enter on a mac, one combo elsewhere", () => {
  assert.equal(combosOf("composer.flip", defaultBindings("mac")).length, 2);
  assert.equal(combosOf("composer.flip", defaultBindings("other")).length, 1);
});

test("both combos flip on a mac and a rebound first key keeps the second", () => {
  const storage = memory();

  assert.deepEqual(saveBinding(storage, "composer.flip", "Mod+Shift+Enter", MAC), { ok: true });

  const { bindings } = loadBindings(storage, MAC);
  const ctrl = press({ key: "Enter", ctrlKey: true });
  const moved = press({ key: "Enter", metaKey: true, shiftKey: true });
  const old = press({ key: "Enter", metaKey: true });

  assert.ok(matchesAction(ctrl, "composer.flip", bindings));
  assert.ok(matchesAction(moved, "composer.flip", bindings));
  assert.equal(matchesAction(old, "composer.flip", bindings), false);
});

test("a second combo is saved, read back and cleared on its own", () => {
  const storage = memory();

  assert.deepEqual(saveBinding(storage, FIND, "Mod+G", MAC), { ok: true });
  assert.equal(textOf(loadBindings(storage, MAC).bindings, FIND), "Mod+G");
  assert.equal(textOf(loadBindings(storage, MAC).bindings, "find.chat"), "Mod+F");

  saveBinding(storage, FLIP, null, MAC);
  assert.equal(combosOf("composer.flip", loadBindings(storage, MAC).bindings).length, 1);
});

test("old flat files with one combo per action still read", () => {
  const storage = memory(JSON.stringify({ "find.chat": "Mod+G", "palette.open": null }));
  const { bindings, problems } = loadBindings(storage, MAC);

  assert.deepEqual(problems, []);
  assert.equal(textOf(bindings, "find.chat"), "Mod+G");
  assert.equal(textOf(bindings, "palette.open"), null);
  assert.equal(combosOf("composer.flip", bindings).length, 2);
});

test("old bindings and knownActions files still read", () => {
  const known = ["find.chat", "composer.flip", "palette.open"];
  const storage = memory(
    JSON.stringify({ bindings: { "composer.flip": "Mod+Alt+Enter" }, knownActions: known }),
  );
  const { bindings, problems } = loadBindings(storage, MAC);

  assert.deepEqual(problems, []);
  assert.equal(textOf(bindings, "composer.flip"), "Mod+Alt+Enter");
});

test("a second slot survives the file round trip", () => {
  const storage = memory();

  writeSaved(storage, { [FIND]: "Mod+G" });

  const read = readSaved(storage);

  assert.ok(read.kind === "saved");
  assert.deepEqual(read.saved, { [FIND]: "Mod+G" });
});

test("a key held as another action's second combo is refused for a first", () => {
  const parsed = parseCombo("Ctrl+Enter", "mac");

  assert.ok(parsed.ok);
  assert.deepEqual(checkCollision(parsed.combo, "dictation.hold", defaultBindings("mac"), MAC), {
    kind: "refused",
    reason: "⌃↵ is used by Flip queue and steer",
    by: FLIP,
  });
});

test("a second slot is refused a key another action's first combo holds", () => {
  const parsed = parseCombo("Mod+K", "mac");

  assert.ok(parsed.ok);
  assert.deepEqual(checkCollision(parsed.combo, FIND, defaultBindings("mac"), MAC), {
    kind: "refused",
    reason: "⌘K is used by Command palette",
    by: "palette.open",
  });
  assert.equal(saveBinding(memory(), FIND, "Mod+K", MAC).ok, false);
});

test("an action's own two slots cannot hold the same key", () => {
  assert.equal(saveBinding(memory(), FIND, "Mod+F", MAC).ok, false);
});

test("a saved key wins over a second default that shadows it", () => {
  const storage = memory(JSON.stringify({ "dictation.hold": "Ctrl+Enter" }));
  const { bindings, problems } = loadBindings(storage, MAC);

  assert.deepEqual(problems, []);
  assert.equal(textOf(bindings, "dictation.hold"), "Ctrl+Enter");
  assert.equal(combosOf("composer.flip", bindings).length, 1);
});

test("only handler-backed actions take a second key", () => {
  assert.equal(pairable("find.chat"), true);
  assert.equal(pairable("dictation.hold"), false);
  assert.equal(pairable("chat.recent.next"), false);
});
