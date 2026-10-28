import assert from "node:assert/strict";
import { mock, test } from "node:test";

import {
  applySavedRoundness,
  parseRoundness,
  roundnessState,
  setRoundness,
} from "./roundness-store.ts";

test("a saved roundness reads back", () => {
  assert.equal(parseRoundness("sharp"), "sharp");
  assert.equal(parseRoundness("soft"), "soft");
  assert.equal(parseRoundness("round"), "round");
});

test("absent or unknown roundness reads as round", () => {
  assert.equal(parseRoundness(null), "round");
  assert.equal(parseRoundness(""), "round");
  assert.equal(parseRoundness("square"), "round");
});

test("roundness follows another tab without a mounted picker or duplicate subscriptions", () => {
  const events = new EventTarget();
  const attrs = new Map<string, string>();
  let saved = "round";
  let subscriptions = 0;

  const windowDescriptor = Object.getOwnPropertyDescriptor(globalThis, "window");
  const documentDescriptor = Object.getOwnPropertyDescriptor(globalThis, "document");
  const storage = {
    getItem: () => saved,
    setItem: (_key: string, value: string) => {
      saved = value;
    },
    removeItem() {},
  };

  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: {
      localStorage: storage,
      addEventListener: (...args: Parameters<EventTarget["addEventListener"]>) => {
        subscriptions += 1;
        events.addEventListener(...args);
      },
      removeEventListener: events.removeEventListener.bind(events),
    },
  });
  Object.defineProperty(globalThis, "document", {
    configurable: true,
    value: {
      documentElement: { setAttribute: (key: string, value: string) => attrs.set(key, value) },
    },
  });

  try {
    applySavedRoundness();
    applySavedRoundness();
    saved = "sharp";
    events.dispatchEvent(new Event("storage"));

    assert.equal(attrs.get("data-roundness"), "sharp");
    assert.equal(subscriptions, 1);

    const write = mock.method(storage, "setItem", () => {
      throw new Error("quota");
    });
    const warn = mock.method(console, "warn", () => {});

    assert.equal(setRoundness("soft"), false);
    assert.deepEqual(roundnessState(), { value: "soft", unsaved: true });
    assert.equal(attrs.get("data-roundness"), "soft");

    write.mock.restore();
    warn.mock.restore();
    assert.equal(setRoundness("round"), true);
    assert.deepEqual(roundnessState(), { value: "round", unsaved: false });
  } finally {
    if (windowDescriptor) {
      Object.defineProperty(globalThis, "window", windowDescriptor);
    } else {
      Reflect.deleteProperty(globalThis, "window");
    }

    if (documentDescriptor) {
      Object.defineProperty(globalThis, "document", documentDescriptor);
    } else {
      Reflect.deleteProperty(globalThis, "document");
    }
  }
});
