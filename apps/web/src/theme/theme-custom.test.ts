import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "./theme-builtins.ts";
import { readCustomTheme, saveCustomTheme } from "./theme-custom.ts";
import type { Theme } from "./theme-roles.ts";
import { themeSlug } from "./theme-vscode-fallback.ts";

function memory() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
  };
}

const imported = (label: string): Theme => ({
  ...DARK_THEME,
  name: themeSlug(label),
  label,
});

function savedNames(labels: readonly string[]): string[] {
  const storage = memory();
  let themes: readonly Theme[] = [];

  for (const label of labels) {
    const result = saveCustomTheme(storage, themes, imported(label));

    assert.equal(result.kind, "saved");

    if (result.kind === "saved") {
      themes = result.themes;
    }
  }

  return themes.map((theme) => `${theme.name} ${theme.label}`);
}

test("distinct labels that slug alike get distinct ids instead of overwriting", () => {
  assert.deepEqual(savedNames(["C++", "C#", "夜", "昼"]), [
    "custom-c C++",
    "custom-c-2 C#",
    "custom-theme 夜",
    "custom-theme-2 昼",
  ]);
});

test("saving the same label again replaces it in place", () => {
  assert.deepEqual(savedNames(["C++", "C#", "C#"]), ["custom-c C++", "custom-c-2 C#"]);
});

test("the saved result names the id the theme was stored under", () => {
  const storage = memory();
  const first = saveCustomTheme(storage, [], imported("C++"));
  const second = saveCustomTheme(
    storage,
    first.kind === "saved" ? first.themes : [],
    imported("C#"),
  );

  assert.equal(second.kind === "saved" ? second.theme.name : null, "custom-c-2");
});

test("a translucent bg is flattened so the edge fade stays opaque", () => {
  const read = readCustomTheme({
    ...imported("Glass"),
    name: "custom-glass",
    colors: { ...DARK_THEME.colors, bg: "#ffffff80" },
  });

  assert.equal(read?.colors.bg.length, 7);
});
