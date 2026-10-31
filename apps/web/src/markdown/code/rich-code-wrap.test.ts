import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingStorage } from "../../settings/device-storage.ts";
import { createCodeWrapStore } from "./rich-code-wrap.ts";
import { createFlagStore } from "../rich/rich-flag-store.ts";

test("identical blocks keep independent wrap state while later blocks use the device default", () => {
  const data = new Map<string, string>();
  const storage: SettingStorage = {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
  const preference = createFlagStore("wrap", () => storage);
  const first = createCodeWrapStore(preference);
  const second = createCodeWrapStore(preference);

  first.set(true);

  assert.equal(first.get(), true);
  assert.equal(second.get(), false);
  assert.equal(createCodeWrapStore(preference).get(), true);

  second.set(false);

  assert.equal(first.get(), true);
  assert.equal(second.get(), false);
  assert.equal(createCodeWrapStore(preference).get(), false);
});
