import assert from "node:assert/strict";
import { test } from "node:test";

import { diagramTheme, isDarkColor, toHex, type Palette } from "./rich-diagram-theme.ts";

const PALETTE: Palette = {
  bg: "#0c0c0d",
  raised: "#151517",
  subtle: "#1c1c1f",
  border: "#35353b",
  text: "#ededef",
  muted: "#a4a4ab",
  accent: "#6cb0ff",
  blue: "#7fb0ff",
  green: "#56c98f",
  amber: "#f0b450",
  red: "#ff8078",
};

test("browser colour strings become hex, so the engine can derive tints from them", () => {
  assert.equal(toHex("rgb(10, 20, 30)"), "#0a141e");
  assert.equal(toHex("rgba(255, 0, 128, 1)"), "#ff0080");
  assert.equal(toHex("color(srgb 0.2 0.4 0.6)"), "#336699");
  assert.equal(toHex("#ABCDEF"), "#abcdef");
});

test("a colour the browser reports in a form we do not read is refused, not guessed", () => {
  for (const css of ["", "red", "oklch(0.5 0.1 200)", "transparent", "rgb(1 2)"]) {
    assert.equal(toHex(css), null, css);
  }
});

test("dark and light backgrounds are told apart", () => {
  assert.equal(isDarkColor("#0c0c0d"), true);
  assert.equal(isDarkColor("#f7f6f3"), false);
});

test("the theme maps app colours onto the engine's variables", () => {
  const theme = diagramTheme(PALETTE);

  assert.equal(theme.dark, true);
  assert.equal(theme.vars["primaryColor"], PALETTE.raised);
  assert.equal(theme.vars["primaryTextColor"], PALETTE.text);
  assert.equal(theme.vars["lineColor"], PALETTE.muted);
  assert.equal(theme.vars["primaryBorderColor"], PALETTE.border);
});

test("equal palettes share a signature and a changed colour changes it, so the cache follows the theme", () => {
  assert.equal(diagramTheme(PALETTE).signature, diagramTheme({ ...PALETTE }).signature);
  assert.notEqual(
    diagramTheme(PALETTE).signature,
    diagramTheme({ ...PALETTE, accent: "#ff0000" }).signature,
  );
});
