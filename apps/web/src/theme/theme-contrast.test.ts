import assert from "node:assert/strict";
import { test } from "node:test";

import { BUILT_IN_THEMES, LIGHT_THEME } from "./theme-builtins.ts";
import { contrastFailures, contrastRatio, INDICATOR_PAIRS, parseHex } from "./theme-contrast.ts";
import { namedThemes } from "./theme-named.ts";

test("parses short, long and alpha hex", () => {
  assert.deepEqual(parseHex("#fff"), [255, 255, 255]);
  assert.deepEqual(parseHex("#0c0c0d"), [12, 12, 13]);
  assert.deepEqual(parseHex("#00000080"), [0, 0, 0]);
  assert.equal(parseHex("rebeccapurple"), null);
});

test("black on white is 21:1", () => {
  assert.equal(contrastRatio("#000000", "#ffffff")?.toFixed(1), "21.0");
});

test("state indicators are checked at 3:1 on every surface", () => {
  assert.ok(INDICATOR_PAIRS.some((pair) => pair.fg === "focus" && pair.bg === "bg-raised"));
  assert.ok(INDICATOR_PAIRS.some((pair) => pair.fg === "accent-tint" && pair.bg === "bg-subtle"));

  const faded = { ...LIGHT_THEME.colors, focus: "#e8e6e0" };

  assert.ok(contrastFailures(faded).some((each) => each.fg === "focus" && each.minimum === 3));
});

test("there are thirteen named themes with unique names", () => {
  const names = namedThemes().map((theme) => theme.name);

  assert.equal(new Set(names).size, 13);
  assert.ok(names.includes("catppuccin-mocha") && names.includes("github-light"));
});

for (const theme of [...BUILT_IN_THEMES, ...namedThemes()]) {
  test(`${theme.name} theme text pairs reach 4.5:1 and indicators 3:1`, () => {
    const failures = contrastFailures(theme.colors).map(
      (each) => `${each.fg} on ${each.bg}: ${each.ratio.toFixed(2)}`,
    );

    assert.deepEqual(failures, []);
  });
}

test("Dusk uses light text on a dark primary button and keeps its violet accent", () => {
  const dusk = namedThemes().find((theme) => theme.name === "dusk");

  assert.ok(dusk);
  assert.equal(dusk.colors.accent, "#12131a");
  assert.equal(dusk.colors["accent-text"], "#e6e7ef");
  assert.equal(dusk.colors["accent-tint"], "#a596f7");
  assert.ok((contrastRatio(dusk.colors["accent-text"], dusk.colors.accent) ?? 0) >= 4.5);
});
