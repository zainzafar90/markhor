import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME, LIGHT_THEME } from "../theme-builtins.ts";
import { themeSections } from "./theme-list-sections.ts";

test("the current theme leads and is not repeated", () => {
  const sections = themeSections([LIGHT_THEME, DARK_THEME], DARK_THEME.name);

  assert.equal(sections[0]?.title, "Current");
  assert.equal(sections[0]?.rows[0]?.theme, DARK_THEME);
  assert.equal(sections.flatMap((entry) => entry.rows).length, 2);
});

test("a lone family folds into Other with a hint", () => {
  const sections = themeSections([LIGHT_THEME], null);

  assert.equal(sections[0]?.title, "Other");
  assert.ok(sections[0]?.rows[0]?.hint);
});
