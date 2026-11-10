import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { takeShellPrompt } from "./shell-prompt-link.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("no prompt without the desktop app", () => {
  Reflect.set(globalThis, "window", {});
  assert.equal(takeShellPrompt(), null);
});

test("takes the held text once", () => {
  let held: string | null = "fix the bug";

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      takePrompt: () => {
        const text = held;

        held = null;
        return text;
      },
    },
  });
  assert.equal(takeShellPrompt(), "fix the bug");
  assert.equal(takeShellPrompt(), null);
});
