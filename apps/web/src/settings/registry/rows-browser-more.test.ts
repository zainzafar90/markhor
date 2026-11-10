import assert from "node:assert/strict";
import { test } from "node:test";

import { BROWSER_MORE_ROWS } from "./rows-browser-more.ts";

test("the home address row clears its saved value", async () => {
  const data = new Map<string, string>([["markhor.preview.home", "localhost:3000"]]);
  const storage = {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  };

  Object.assign(globalThis, {
    window: {
      localStorage: storage,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
    },
  });

  try {
    const row = BROWSER_MORE_ROWS[0];

    assert.equal(await row?.reset?.(), true);
    assert.equal(data.has("markhor.preview.home"), false);
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
});
