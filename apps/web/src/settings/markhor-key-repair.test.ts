import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { repairRenamedKeys } from "./markhor-key-repair.ts";
import { memoryStorage } from "../send/send-record.ts";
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
  const allowed = ["markhor-key-repair.ts", "push-presence.ts"];
  const renamed = sources(src).filter(
    (file) =>
      !allowed.some((name) => file.endsWith(name)) &&
      /["'`|]markhor\.[a-z]/.test(readFileSync(file, "utf8")),
  );

  assert.deepEqual(renamed, []);
  assert.doesNotMatch(readFileSync(join(src, "..", "index.html"), "utf8"), /markhor\.[a-z]/);
});

test("repair copies a markhor key back and removes it", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.theme", "dark");
  storage.setItem("http://mac:7420|markhor.draft:c1", "hi");
  repairRenamedKeys(storage);
  assert.equal(storage.getItem("zenro.theme"), "dark");
  assert.equal(storage.getItem("http://mac:7420|zenro.draft:c1"), "hi");
  assert.equal(storage.getItem("markhor.theme"), null);
  assert.equal(storage.getItem("http://mac:7420|markhor.draft:c1"), null);
});

test("repair never replaces a zenro value and keeps the conflicting markhor one", () => {
  const storage = memoryStorage();

  storage.setItem("zenro.theme", "light");
  storage.setItem("markhor.theme", "dark");
  repairRenamedKeys(storage);
  assert.equal(storage.getItem("zenro.theme"), "light");
  assert.equal(storage.getItem("markhor.theme"), "dark");
});
