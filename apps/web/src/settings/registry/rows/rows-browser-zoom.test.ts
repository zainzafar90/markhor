import assert from "node:assert/strict";
import { test } from "node:test";

import { BROWSER_ZOOM_ROWS } from "./rows-browser-zoom.ts";

test("the zoom row clears its saved value", async () => {
  const data = new Map<string, string>([["markhor.preview.zoom", "150"]]);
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
    assert.equal(await BROWSER_ZOOM_ROWS[0]?.reset?.(), true);
    assert.equal(data.has("markhor.preview.zoom"), false);
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
});
