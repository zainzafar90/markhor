import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { hydrateShortcutFile, mirrorToFile } from "./shortcuts-file-mirror.ts";
import { SHORTCUTS_KEY, writeSaved } from "../shortcuts/shortcut-storage.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

function memory(initial?: string): Storage {
  const data = new Map<string, string>();

  if (initial !== undefined) {
    data.set(SHORTCUTS_KEY, initial);
  }

  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  } as Storage;
}

function desktopWith(file: {
  read: () => Promise<string | null>;
  write: (t: string | null) => Promise<void>;
}) {
  Reflect.set(globalThis, "window", { __markhorShell: { shortcutsFile: file } });
}

test("the file wins over web storage at startup", async () => {
  const storage = memory('{"old":"x"}');

  desktopWith({ read: () => Promise.resolve('{"new":"y"}'), write: () => Promise.resolve() });
  await hydrateShortcutFile(storage, SHORTCUTS_KEY);
  assert.equal(storage.getItem(SHORTCUTS_KEY), '{"new":"y"}');
});

test("startup hydration takes the cross-window save lock", async () => {
  const names: string[] = [];

  desktopWith({ read: () => Promise.resolve('{"new":"y"}'), write: () => Promise.resolve() });
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      locks: { request: (name: string, work: () => unknown) => (names.push(name), work()) },
    },
  });

  await hydrateShortcutFile(memory('{"old":"x"}'), SHORTCUTS_KEY);
  Reflect.deleteProperty(globalThis, "navigator");

  assert.deepEqual(names, ["markhor.shortcuts.save"]);
});

test("web shortcuts seed a missing file once", async () => {
  const written: unknown[] = [];

  desktopWith({
    read: () => Promise.resolve(null),
    write: (text) => {
      written.push(text);
      return Promise.resolve();
    },
  });
  await hydrateShortcutFile(memory('{"old":"x"}'), SHORTCUTS_KEY);
  assert.deepEqual(written, ['{"old":"x"}']);
});

test("an unreadable file leaves web storage alone", async () => {
  const storage = memory('{"old":"x"}');

  desktopWith({ read: () => Promise.reject(new Error("bad")), write: () => Promise.resolve() });
  await hydrateShortcutFile(storage, SHORTCUTS_KEY);
  assert.equal(storage.getItem(SHORTCUTS_KEY), '{"old":"x"}');
});

test("a browser tab has no file and is untouched", async () => {
  Reflect.set(globalThis, "window", {});
  await hydrateShortcutFile(memory('{"old":"x"}'), SHORTCUTS_KEY);
  assert.doesNotThrow(() => mirrorToFile("{}"));
});

test("saving shortcuts writes the file, clearing removes it", () => {
  const written: unknown[] = [];

  desktopWith({
    read: () => Promise.resolve(null),
    write: (text) => {
      written.push(text);
      return Promise.resolve();
    },
  });
  assert.deepEqual(writeSaved(memory(), { "chat.new": "Mod+j" }), { ok: true });
  assert.deepEqual(writeSaved(memory(), {}), { ok: true });
  assert.equal(written.length, 2);
  assert.match(String(written[0]), /Mod\+j/);
  assert.equal(written[1], null);
});
