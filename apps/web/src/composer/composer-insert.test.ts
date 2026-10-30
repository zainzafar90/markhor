import assert from "node:assert/strict";
import { test } from "node:test";

import {
  insertIntoComposer,
  registerInserter,
  registerUpdater,
  updateComposer,
  withSnippet,
} from "./composer-insert.ts";

class MemoryStorage implements Storage {
  readonly items = new Map<string, string>();

  get length(): number {
    return this.items.size;
  }

  clear(): void {
    this.items.clear();
  }

  getItem(key: string): string | null {
    return this.items.get(key) ?? null;
  }

  key(index: number): string | null {
    return [...this.items.keys()][index] ?? null;
  }

  removeItem(key: string): void {
    this.items.delete(key);
  }

  setItem(key: string, value: string): void {
    this.items.set(key, value);
  }
}

test("a snippet never glues onto the last word", () => {
  assert.equal(withSnippet("", "`a.ts`"), "`a.ts`");
  assert.equal(withSnippet("look at", "`a.ts`"), "look at `a.ts`");
  assert.equal(withSnippet("look at\n", "`a.ts`"), "look at\n`a.ts`");
});

test("an open composer gets the insert, and a closed one stops getting it", () => {
  const got: string[] = [];
  const stop = registerInserter("chat", (snippet) => got.push(snippet));

  insertIntoComposer("chat", "`x`");
  stop();

  assert.deepEqual(got, ["`x`"]);
});

test("an open composer gets the change applied to its own text", () => {
  const seen: string[] = [];
  const stop = registerUpdater("chat-u", (change) => seen.push(change("mine")));

  updateComposer("chat-u", (text) => `${text}!`);
  stop();

  assert.deepEqual(seen, ["mine!"]);
});

test("a closed composer keeps the change in its saved draft", () => {
  const storage = new MemoryStorage();

  Object.defineProperty(globalThis, "localStorage", { value: storage, configurable: true });

  updateComposer("chat-closed", (text) => `${text}hello`);
  updateComposer("chat-closed", (text) => `${text} again`);

  assert.equal(storage.getItem("markhor.draft:chat-closed"), "hello again");
});
