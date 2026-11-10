import assert from "node:assert/strict";
import { test } from "node:test";

import { DIFF_ROWS } from "./rows-w22.ts";

const KEYS: Record<string, string> = {
  "Side by side diffs": "markhor.diff-split",
  "Wrap long diff lines": "markhor.diff-wrap",
  "Ignore whitespace in diffs": "markhor.diff-ignore-space",
  "Hide test files in diffs": "markhor.diff-hide-tests",
  "Blue and orange diff colors": "markhor.diff-alt-colors",
  "Wrap long code lines": "markhor.code-wrap",
};

test("diff and code wrap rows clear their own saved flag", async () => {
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
    assert.equal(DIFF_ROWS.length, Object.keys(KEYS).length);

    for (const row of DIFF_ROWS) {
      const key = KEYS[row.label] ?? "missing";

      data.set(key, "1");
      assert.equal(await row.reset?.(), true, row.label);
      assert.equal(data.has(key), false, row.label);
    }
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
});
