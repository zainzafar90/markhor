import assert from "node:assert/strict";
import { test } from "node:test";

import { BUILT_IN_THEMES } from "../theme/theme-builtins.ts";
import { contrastFailures } from "../theme/theme-contrast.ts";
import { loadMoreThemes, namedThemes } from "../theme/theme-named.ts";
import { adjustContrast, contrastShift } from "./feel-contrast-adjust.ts";

await loadMoreThemes();

const LEVELS = [50, 70, 100, 130, 200];

test("the default level changes nothing", () => {
  const [theme] = BUILT_IN_THEMES;

  assert.ok(theme);
  assert.deepEqual(adjustContrast(theme.colors, theme.scheme, 100), {});
});

test("levels outside the slider clamp", () => {
  assert.equal(contrastShift(10), -0.5);
  assert.equal(contrastShift(900), 1);
});

test("a higher level separates text from the ground", () => {
  const [light] = BUILT_IN_THEMES;

  assert.ok(light);

  const changes = adjustContrast(light.colors, light.scheme, 200);

  assert.notEqual(changes["text-faint"], light.colors["text-faint"]);
});

for (const theme of [...BUILT_IN_THEMES, ...namedThemes()]) {
  test(`${theme.name} keeps every contrast floor at every level`, () => {
    const base = contrastFailures(theme.colors).length;

    for (const level of LEVELS) {
      const adjusted = { ...theme.colors, ...adjustContrast(theme.colors, theme.scheme, level) };

      assert.ok(contrastFailures(adjusted).length <= base, `${theme.name} at ${level}`);
    }
  });
}
