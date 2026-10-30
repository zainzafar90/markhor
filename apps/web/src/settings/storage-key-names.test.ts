import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { THEME_STORAGE_KEY } from "../theme/theme-choice.ts";
import { DRAFT_PREFIX } from "../composer/composer-draft.ts";
import { SHORTCUTS_KEY } from "../shortcuts/shortcut-storage.ts";

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);

    if (statSync(path).isDirectory()) {
      return sources(path);
    }

    return /\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name) ? [path] : [];
  });
}

test("browser storage names keep their original zenro spelling", () => {
  assert.equal(THEME_STORAGE_KEY, "zenro.theme");
  assert.equal(DRAFT_PREFIX, "zenro.draft:");
  assert.equal(SHORTCUTS_KEY, "zenro.shortcuts");

  const src = join(import.meta.dirname, "..");
  const renamed = sources(src).filter(
    (file) =>
      !file.endsWith("push-presence.ts") && /["'`|]markhor\.[a-z]/.test(readFileSync(file, "utf8")),
  );

  assert.deepEqual(renamed, []);
  assert.doesNotMatch(readFileSync(join(src, "..", "index.html"), "utf8"), /markhor\.[a-z]/);
});
