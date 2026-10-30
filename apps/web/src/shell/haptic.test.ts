import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { haptic } from "./haptic.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("does nothing without the phone app", () => {
  Reflect.set(globalThis, "window", {});
  assert.doesNotThrow(() => haptic("send"));
});

test("asks the app for the kind", () => {
  const kinds: unknown[] = [];

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      haptic: (kind: unknown) => {
        kinds.push(kind);
        return Promise.resolve();
      },
    },
  });
  haptic("approve");
  assert.deepEqual(kinds, ["approve"]);
});

test("an app failure does not throw", async () => {
  Reflect.set(globalThis, "window", {
    __markhorShell: { haptic: () => Promise.reject(new Error("no")) },
  });
  haptic("stop");
  await new Promise((resolve) => setTimeout(resolve, 0));
});
