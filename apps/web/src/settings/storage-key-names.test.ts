import assert from "node:assert/strict";
import { test } from "node:test";

import { THEME_STORAGE_KEY } from "../theme/theme-choice.ts";
import { DRAFT_PREFIX } from "../composer/composer-draft.ts";
import { SHORTCUTS_KEY } from "../shortcuts/shortcut-storage.ts";

test("browser storage names use the markhor spelling", () => {
  assert.equal(THEME_STORAGE_KEY, "markhor.theme");
  assert.equal(DRAFT_PREFIX, "markhor.draft:");
  assert.equal(SHORTCUTS_KEY, "markhor.shortcuts");
});
