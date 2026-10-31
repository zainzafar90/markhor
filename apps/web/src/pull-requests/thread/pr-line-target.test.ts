import assert from "node:assert/strict";
import { test } from "node:test";

import { holdHandlers } from "./pr-line-press.ts";

test("mouse code presses preserve native selection without starting reviews", () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, "Element");

  Object.defineProperty(globalThis, "Element", {
    configurable: true,
    value: class {
      closest(): null {
        return null;
      }
    },
  });

  let prevented = false;
  let picked = false;
  const handlers = holdHandlers(
    () => (picked = true),
    () => (picked = true),
  );
  const event = {
    pointerType: "mouse",
    button: 0,
    pointerId: 1,
    target: new EventTarget(),
    currentTarget: {} as HTMLDivElement,
    preventDefault: () => (prevented = true),
  };

  try {
    Reflect.apply(handlers.onPointerDown!, null, [event]);
    Reflect.apply(handlers.onPointerUp!, null, [event]);
  } finally {
    if (original) {
      Object.defineProperty(globalThis, "Element", original);
    } else {
      Reflect.deleteProperty(globalThis, "Element");
    }
  }

  assert.equal(prevented, false);
  assert.equal(picked, false);
});
