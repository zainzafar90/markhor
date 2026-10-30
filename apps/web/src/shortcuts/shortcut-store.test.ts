import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings, type ActionId, type Bindings } from "./shortcut-actions.ts";
import { serializeCombo } from "./shortcut-combo.ts";
import { loadBindings, resetBinding, saveBinding } from "./shortcut-store.ts";

const ENV = { platform: "mac", desktopApp: true } as const;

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

function textIn(bindings: Bindings, id: ActionId): string | null | undefined {
  const combo = bindings.get(id);

  return combo === undefined ? undefined : combo && serializeCombo(combo, "mac");
}

function textOf(storage: ReturnType<typeof memory>, id: ActionId): string | null | undefined {
  return textIn(loadBindings(storage, ENV).bindings, id);
}

test("nothing saved means every default and no problems", () => {
  const loaded = loadBindings(memory(), ENV);

  assert.deepEqual(loaded.problems, []);
  assert.deepEqual([...loaded.bindings], [...defaultBindings("mac")]);
});

test("a saved binding is used on the next load as platform-neutral text", () => {
  const storage = memory();
  const result = saveBinding(storage, "dictation.hold", "Mod+Alt+D", ENV);

  assert.deepEqual(result, { ok: true });
  assert.equal(textOf(storage, "dictation.hold"), "Mod+Alt+D");
});

test("Backspace-cleared stays Unassigned, not the default", () => {
  const storage = memory();

  saveBinding(storage, "dictation.hold", null, ENV);

  assert.equal(textOf(storage, "dictation.hold"), null);
});

test("an unknown id and bad text are reported and only the bad ones fall back", () => {
  const storage = memory(
    JSON.stringify({ "nope.action": "Mod+J", "palette.open": "Mod+Wibble", "find.chat": "Mod+G" }),
  );
  const loaded = loadBindings(storage, ENV);

  assert.deepEqual(loaded.problems.map((problem) => problem.id).toSorted(), [
    "nope.action",
    "palette.open",
  ]);
  assert.equal(textIn(loaded.bindings, "find.chat"), "Mod+G");
  assert.equal(textIn(loaded.bindings, "palette.open"), "Mod+K");
});

test("a saved key that clashes with a Markhor action falls back alone and says why", () => {
  const storage = memory(JSON.stringify({ "dictation.hold": "Mod+K" }));
  const loaded = loadBindings(storage, ENV);

  assert.equal(loaded.problems.length, 1);
  assert.equal(loaded.problems[0]?.id, "dictation.hold");
  assert.match(loaded.problems[0]?.reason ?? "", /used by Command palette/);
  assert.equal(textIn(loaded.bindings, "dictation.hold"), "Mod+Shift+Space");
});

test("two actions that swap keys are both kept", () => {
  const storage = memory(JSON.stringify({ "palette.open": "Mod+F", "find.chat": "Mod+K" }));
  const loaded = loadBindings(storage, ENV);

  assert.deepEqual(loaded.problems, []);
  assert.equal(textIn(loaded.bindings, "palette.open"), "Mod+F");
  assert.equal(textIn(loaded.bindings, "find.chat"), "Mod+K");
});

test("saved text that is not JSON is reported, not silently dropped", () => {
  const loaded = loadBindings(memory("{oops"), ENV);

  assert.equal(loaded.problems.length, 1);
  assert.match(loaded.problems[0]?.reason ?? "", /could not be read/);
});

test("reset removes only that action's saved key and leaves the others", () => {
  const storage = memory(JSON.stringify({ "dictation.hold": "Mod+Alt+D", "find.chat": "Mod+G" }));
  const result = resetBinding(storage, "dictation.hold", ENV);

  assert.deepEqual(result, { ok: true });
  assert.equal(textOf(storage, "dictation.hold"), "Mod+Shift+Space");
  assert.equal(textOf(storage, "find.chat"), "Mod+G");
});

test("reset with nothing saved is fine and writes nothing", () => {
  const storage = memory();

  assert.deepEqual(resetBinding(storage, "dictation.hold", ENV), { ok: true });
  assert.equal(storage.getItem("markhor.shortcuts"), null);
});

test("saving a clashing key is refused and writes nothing", () => {
  const storage = memory();
  const result = saveBinding(storage, "dictation.hold", "Mod+K", ENV);

  assert.equal(result.ok, false);
  assert.equal(storage.getItem("markhor.shortcuts"), null);
});

test("storage that throws is a failed save with a reason", () => {
  const broken = {
    getItem: (): string | null => {
      throw new Error("blocked");
    },
    setItem: (): void => {
      throw new Error("blocked");
    },
    removeItem: (): void => {
      throw new Error("blocked");
    },
  };
  const result = saveBinding(broken, "dictation.hold", "Mod+Alt+D", ENV);

  assert.equal(result.ok, false);
  assert.equal(loadBindings(broken, ENV).problems.length, 1);
});

test("reset is refused when the default key now belongs to another action", () => {
  const saved = JSON.stringify({ "chat.new": "Mod+K", "palette.open": "Mod+N" });
  const storage = memory(saved);
  const result = resetBinding(storage, "chat.new", ENV);

  assert.equal(result.ok, false);
  assert.equal(storage.getItem("markhor.shortcuts"), saved);
  assert.equal(textOf(storage, "palette.open"), "Mod+N");
});

test("one corrupt value is reported alone and the valid bindings are kept", () => {
  const loaded = loadBindings(
    memory(JSON.stringify({ "find.chat": "Mod+G", "chat.new": 42 })),
    ENV,
  );

  assert.equal(textIn(loaded.bindings, "find.chat"), "Mod+G");
  assert.equal(textIn(loaded.bindings, "chat.new"), "Mod+N");
  assert.deepEqual(
    loaded.problems.map((problem) => problem.id),
    ["chat.new"],
  );
});
