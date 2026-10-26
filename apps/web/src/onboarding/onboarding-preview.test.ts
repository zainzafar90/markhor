import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME, LIGHT_THEME } from "../theme/theme-builtins.ts";
import { previewBackground } from "./onboarding-preview.ts";

test("the light and dark previews paint with the built-in themes, so they cannot drift from them", () => {
  assert.ok(previewBackground("light").includes(LIGHT_THEME.colors.bg));
  assert.ok(previewBackground("dark").includes(DARK_THEME.colors.bg));
  assert.ok(!previewBackground("light").includes(DARK_THEME.colors.bg));
});

test("the system preview shows both halves, because it follows the device", () => {
  const system = previewBackground("system");

  assert.ok(system.includes(LIGHT_THEME.colors.bg));
  assert.ok(system.includes(DARK_THEME.colors.bg));
});
