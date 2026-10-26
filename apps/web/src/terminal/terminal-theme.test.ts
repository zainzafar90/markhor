import assert from "node:assert/strict";
import { test } from "node:test";

import { buildXtermTheme } from "./terminal-theme.ts";

test("every colour comes from an app theme token so the terminal follows the theme", () => {
  const asked: string[] = [];
  const theme = buildXtermTheme((token) => {
    asked.push(token);

    return `rgb(${token})`;
  });

  assert.equal(theme.background, "rgb(bg)");
  assert.equal(theme.foreground, "rgb(text)");
  assert.equal(theme.red, "rgb(tone-red)");
  assert.ok(asked.every((token) => /^[a-z-]+$/.test(token)));
});

test("the cursor and selection are distinct from the background", () => {
  const theme = buildXtermTheme((token) => token);

  assert.notEqual(theme.cursor, theme.background);
  assert.notEqual(theme.selectionBackground, theme.background);
});
