import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "../theme-builtins.ts";
import { exportFileName, exportThemeFile, parseThemeFile } from "./theme-file.ts";

const theme = { ...DARK_THEME, name: "custom-night", label: "Night" };

test("an exported theme imports back unchanged", () => {
  const result = parseThemeFile(exportThemeFile(theme));

  assert.deepEqual(result, { kind: "ok", theme });
  assert.equal(exportFileName(theme), "night.markhor-theme.json");
});

function message(text: string): string {
  const result = parseThemeFile(text);

  return result.kind === "invalid" ? result.message : "ok";
}

test("bad files are refused with a plain message", () => {
  const file = JSON.parse(exportThemeFile(theme));

  assert.match(message("{nope"), /not valid JSON/);
  assert.match(message("[]"), /not a Markhor theme/);
  assert.match(message(JSON.stringify({ ...file, format: "other" })), /not a Markhor theme/);
  assert.match(message(JSON.stringify({ ...file, version: 2 })), /not a Markhor theme/);
  assert.match(message(JSON.stringify({ ...file, label: "" })), /short name/);
  assert.match(message(JSON.stringify({ ...file, scheme: "grey" })), /short name/);
  assert.match(
    message(JSON.stringify({ ...file, colors: { ...file.colors, bg: "url(x)" } })),
    /hex colour/,
  );
  assert.match(message(JSON.stringify({ ...file, colors: {} })), /hex colour/);
  assert.match(message(" ".repeat(70_000)), /too large/);
});
