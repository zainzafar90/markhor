import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { deliverPrompt, dismissHeldPrompt, retryHeldPrompt } from "./prompt-link-held.ts";

const KEY = "markhor.draft:chat-1";

function fakeWindow(storage: Map<string, string>, refuse: { on: boolean }): void {
  Reflect.set(globalThis, "window", { location: { search: "?c=chat-1" } });
  Reflect.set(globalThis, "localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => {
      if (refuse.on) {
        throw new Error("quota");
      }

      storage.set(key, value);
    },
    removeItem: (key: string) => storage.delete(key),
  });
}

afterEach(() => {
  dismissHeldPrompt();
  Reflect.deleteProperty(globalThis, "window");
  Reflect.deleteProperty(globalThis, "localStorage");
});

test("a prompt that cannot be saved is kept and saves on retry", () => {
  const storage = new Map<string, string>();
  const refuse = { on: true };
  const warn = console.warn;

  console.warn = () => undefined;
  fakeWindow(storage, refuse);
  deliverPrompt("fix the bug");
  assert.equal(storage.get(KEY), undefined);

  refuse.on = false;
  retryHeldPrompt();
  console.warn = warn;
  assert.equal(storage.get(KEY), "fix the bug");

  retryHeldPrompt();
  assert.equal(storage.get(KEY), "fix the bug");
});

test("a held prompt retries into its own chat, not the open one", () => {
  const storage = new Map<string, string>();
  const refuse = { on: true };
  const warn = console.warn;

  console.warn = () => undefined;
  fakeWindow(storage, refuse);
  deliverPrompt("fix the bug");
  Reflect.set(globalThis, "window", { location: { search: "?c=chat-2" } });
  refuse.on = false;
  retryHeldPrompt();
  console.warn = warn;
  assert.equal(storage.get(KEY), "fix the bug");
  assert.equal(storage.get("markhor.draft:chat-2"), undefined);
});
