import assert from "node:assert/strict";
import { test } from "node:test";

import { shellRecognizer, type ShellDictation } from "../dictation/dictation-shell.ts";
import { reopening } from "./voice-mode-reopen.ts";

test("a hide while the native start is in flight cancels it once the start lands", async () => {
  let land: (() => void) | null = null;
  let active = false;
  let cancels = 0;
  const shell: ShellDictation = {
    start: () =>
      new Promise((resolve) => {
        land = () => {
          active = true;
          resolve(1);
        };
      }),
    stop: () => Promise.resolve(),
    cancel() {
      cancels += 1;
      active = false;
      return Promise.resolve();
    },
    languages: () => Promise.resolve([]),
    openSettings: () => Promise.resolve(),
    subscribe: () => () => {},
  };
  const take = reopening(shellRecognizer(shell), () => 0).start({ language: null }, () => {});
  const closing = take.cancel();

  assert.ok(land !== null);
  (land as () => void)();
  assert.equal(await closing, true);
  assert.equal(active, false);
  assert.equal(cancels, 1);
});
