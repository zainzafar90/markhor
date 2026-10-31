import assert from "node:assert/strict";
import { test } from "node:test";

import * as slots from "./deck-slots-store.ts";

test("first appearances save slots and reorder retains shelved slots", (context) => {
  const values = new Map<string, string>();
  const original = Object.getOwnPropertyDescriptor(globalThis, "window");
  let blocked = false;

  context.mock.method(console, "warn", () => {});

  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: {
      localStorage: {
        getItem: (key: string) => values.get(key) ?? null,
        setItem: (key: string, value: string) => {
          if (blocked) {
            throw new Error("storage blocked");
          }

          values.set(key, value);
        },
      },
    },
  });

  try {
    assert.equal(typeof slots.rememberDeckSlots, "function");
    slots.rememberDeckSlots(["mac:a", "mac:b", "mac:shelved"]);
    assert.deepEqual(JSON.parse(values.get("markhor.deck-slots")!), [
      "mac:a",
      "mac:b",
      "mac:shelved",
    ]);
    slots.rememberDeckSlots(["mac:b", "mac:a", "remote:c"]);
    assert.deepEqual(JSON.parse(values.get("markhor.deck-slots")!), [
      "mac:a",
      "mac:b",
      "mac:shelved",
      "remote:c",
    ]);
    slots.saveDeckSlots(["remote:c", "mac:a", "mac:b"]);
    assert.deepEqual(JSON.parse(values.get("markhor.deck-slots")!), [
      "remote:c",
      "mac:a",
      "mac:shelved",
      "mac:b",
    ]);

    blocked = true;
    slots.rememberDeckSlots(["mac:late"]);
    blocked = false;
    slots.saveDeckSlots(["mac:a", "mac:b"]);
    assert.ok(JSON.parse(values.get("markhor.deck-slots")!).includes("mac:late"));
  } finally {
    if (original) {
      Object.defineProperty(globalThis, "window", original);
    } else {
      Reflect.deleteProperty(globalThis, "window");
    }
  }
});
