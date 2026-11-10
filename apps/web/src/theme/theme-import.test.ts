import assert from "node:assert/strict";
import { test } from "node:test";

import { exportThemeFile } from "./editor/theme-file.ts";
import { BUILT_IN_THEMES, DARK_THEME } from "./theme-builtins.ts";
import { importTheme } from "./theme-import.ts";

const theme = { ...DARK_THEME, name: "custom-mine", label: "Mine" };

test("a Markhor theme file imports with every role mapped", () => {
  const result = importTheme(exportThemeFile(theme), "mine.json", BUILT_IN_THEMES);

  assert.equal(result.kind, "ok");
  assert.equal(result.kind === "ok" && result.theme.label, "Mine");
  assert.equal(result.kind === "ok" && result.theme.colors.bg, theme.colors.bg);
});

test("a newer Markhor file version is refused with a clear message", () => {
  const text = exportThemeFile(theme).replace('"version": 1', '"version": 2');
  const result = importTheme(text, null, BUILT_IN_THEMES);

  assert.equal(result.kind === "invalid" && /version/.test(result.message), true);
});

test("a Markhor file with a bad colour is invalid, not partial", () => {
  const text = exportThemeFile(theme).replace(theme.colors.bg, "red");
  const result = importTheme(text, null, BUILT_IN_THEMES);

  assert.equal(result.kind, "invalid");
});

test("other JSON still goes through the VS Code import", () => {
  const text = '{ "type": "dark", "colors": { "editor.background": "#101010" } }';

  assert.equal(importTheme(text, null, BUILT_IN_THEMES).kind, "ok");
  assert.equal(importTheme("not json", null, BUILT_IN_THEMES).kind, "invalid");
});
