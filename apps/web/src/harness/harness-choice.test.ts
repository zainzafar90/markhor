import assert from "node:assert/strict";
import { test } from "node:test";

import {
  chosenHarness,
  pickerFor,
  readRememberedHarness,
  rememberHarness,
} from "./harness-choice.ts";

test("the picker is hidden when one harness is enabled", () => {
  const picker = pickerFor(["codex"], "claude");

  assert.deepEqual(picker, { kind: "single", harness: "codex" });
  assert.equal(chosenHarness(picker), "codex");
});

test("the picker preselects the default, or the remembered choice while enabled", () => {
  assert.deepEqual(pickerFor(["claude", "codex"], null), {
    kind: "choose",
    options: ["claude", "codex"],
    selected: "claude",
  });
  assert.equal(chosenHarness(pickerFor(["claude", "codex"], "codex")), "codex");
  assert.equal(chosenHarness(pickerFor(["claude", "codex"], "opencode")), "claude");
});

test("before the environment loads the server default is used", () => {
  const picker = pickerFor(null, "codex");

  assert.deepEqual(picker, { kind: "unknown" });
  assert.equal(chosenHarness(picker), null);
});

test("the remembered choice survives storage, and storage failures are ignored", () => {
  const values = new Map<string, string>();
  const storage = {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
  };
  const broken = {
    getItem: (): string | null => {
      throw new Error("blocked");
    },
    setItem: (): void => {
      throw new Error("blocked");
    },
  };

  rememberHarness(storage, "opencode");
  assert.equal(readRememberedHarness(storage), "opencode");
  assert.doesNotThrow(() => rememberHarness(broken, "codex"));
  assert.equal(readRememberedHarness(broken), null);
});
