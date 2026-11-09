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
    __markhorShell: {
      shortcutsFile: { read: () => Promise.resolve(null), write },
    },
  });
}

test("a failed file write is reported and storage rolls back", async () => {
  const storage = memory('{"old":"x"}');

  desktop(() => Promise.reject(new Error("disk full")));

  const result = await persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));

  assert.equal(result.ok, false);
  assert.equal(storage.getItem(SHORTCUTS_KEY), '{"old":"x"}');
});

test("a failed earlier save cannot overwrite a later one", async () => {
  const storage = memory('{"old":"x"}');
  const writes: Array<(failed: boolean) => void> = [];

  desktop(
    () =>
      new Promise<void>((resolve, reject) => {
        writes.push((failed) => (failed ? reject(new Error("disk full")) : resolve()));
      }),
  );

  const first = persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));
  const second = persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+k" }));

  await new Promise((resolve) => setTimeout(resolve, 0));
  writes[0]?.(true);
  assert.equal((await first).ok, false);
  await new Promise((resolve) => setTimeout(resolve, 0));
  writes[1]?.(false);

  assert.deepEqual(await second, { ok: true });
  assert.match(String(storage.getItem(SHORTCUTS_KEY)), /Mod\+k/);
});

test("a failed save leaves a newer write from another window", async () => {
  const storage = memory('{"old":"x"}');
  const rejects: Array<(error: Error) => void> = [];

  desktop(() => new Promise<void>((_, reject) => void rejects.push(reject)));

  const first = persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));

  await new Promise((resolve) => setTimeout(resolve, 0));
  storage.setItem(SHORTCUTS_KEY, '{"other":"window"}');
  rejects[0]?.(new Error("disk full"));

  assert.equal((await first).ok, false);
  assert.equal(storage.getItem(SHORTCUTS_KEY), '{"other":"window"}');
});

test("saves take one cross-window lock", async () => {
  const storage = memory('{"old":"x"}');
  const names: string[] = [];

  desktop(() => Promise.resolve());
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      locks: { request: (name: string, work: () => unknown) => (names.push(name), work()) },
    },
  });

  await persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));
  Reflect.deleteProperty(globalThis, "navigator");

  assert.equal(names.length, 1);
});

test("a saved file write reports success", async () => {
  const storage = memory('{"old":"x"}');

  desktop(() => Promise.resolve());

  const result = await persisted(storage, () => writeSaved(storage, { "chat.new": "Mod+j" }));

  assert.deepEqual(result, { ok: true });
  assert.match(String(storage.getItem(SHORTCUTS_KEY)), /Mod\+j/);
});
