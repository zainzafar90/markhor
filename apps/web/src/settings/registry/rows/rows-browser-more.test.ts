import assert from "node:assert/strict";
import { test } from "node:test";

import { BROWSER_MORE_ROWS } from "./rows-browser-more.ts";

const KEYS: Record<string, string> = {
  "Preview home address": "markhor.preview.home",
  "Open a lone server automatically": "markhor.preview.lone-hold",
  "Open local links in the preview": "markhor.preview.link-in-pane",
  "Search engine": "markhor.preview.search",
};

test("browser rows clear their own saved value", async () => {
  const data = new Map<string, string>();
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
    assert.equal(BROWSER_MORE_ROWS.length, Object.keys(KEYS).length);

    for (const row of BROWSER_MORE_ROWS) {
      const key = KEYS[row.label] ?? "missing";

      data.set(key, "1");
      assert.equal(await row.reset?.(), true, row.label);
      assert.equal(data.has(key), false, row.label);
    }
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
});
