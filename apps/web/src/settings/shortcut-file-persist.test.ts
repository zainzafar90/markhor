import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { SHORTCUTS_KEY, writeSaved } from "../shortcuts/shortcut-storage.ts";
import { persisted } from "./shortcut-file-persist.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

function memory(initial: string): Storage {
  const data = new Map<string, string>([[SHORTCUTS_KEY, initial]]);

  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  } as Storage;
}

function desktop(write: (text: string | null) => Promise<void>): void {
  Reflect.set(globalThis, "window", {
    __markhorShell: { shortcutsFile: { read: () => Promise.resolve(null), write } },
  });
}

test("a failed file write is reported and storage rolls back", async () => {
  const storage = memory('{"old":"x"}');

  desktop(() => Promise.reject(new Error("disk full")));

  const result = await persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));

  assert.equal(result.ok, false);
  assert.equal(storage.getItem(SHORTCUTS_KEY), '{"old":"x"}');
});

test("a saved file write reports success", async () => {
  const storage = memory('{"old":"x"}');

  desktop(() => Promise.resolve());

  const result = await persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));

  assert.deepEqual(result, { ok: true });
  assert.match(String(storage.getItem(SHORTCUTS_KEY)), /Mod\+j/);
});
