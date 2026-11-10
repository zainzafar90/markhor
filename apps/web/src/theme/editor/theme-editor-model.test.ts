import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME, LIGHT_THEME } from "../theme-builtins.ts";
import {
  contrastWarnings,
  draftFrom,
  draftTheme,
  pickerValue,
  roleGroups,
  setRole,
  startTheme,
  withAlpha,
} from "./theme-editor-model.ts";
import { THEME_ROLES } from "../theme-roles.ts";

test("setRole normalises and ignores bad values", () => {
  const draft = draftFrom(DARK_THEME);

  assert.equal(setRole(draft, "accent", "#ABC").colors.accent, "#aabbcc");
  assert.equal(setRole(draft, "accent", "red"), draft);
});

test("draftTheme names, slugs and derives the scheme from the ground", () => {
  const light = draftTheme({ label: "  My Light  ", colors: LIGHT_THEME.colors });
  const dark = draftTheme({ label: "Night", colors: DARK_THEME.colors });

  assert.equal(light.name, "custom-my-light");
  assert.equal(light.label, "My Light");
  assert.equal(light.scheme, "light");
  assert.equal(dark.scheme, "dark");
});

test("built-in themes raise no warnings; a faint text colour does", () => {
  assert.deepEqual(contrastWarnings(DARK_THEME.colors), []);

  const faint = setRole(draftFrom(DARK_THEME), "text", DARK_THEME.colors.bg);
  const warnings = contrastWarnings(faint.colors);

  assert.ok(warnings.length > 0);
  assert.match(warnings[0] ?? "", /^text on bg is 1\.0:1; it needs 4\.5:1\.$/);
});

test("alpha survives a colour pick", () => {
  assert.equal(pickerValue("#11223380"), "#112233");
  assert.equal(withAlpha("#11223380", "#445566"), "#44556680");
  assert.equal(withAlpha("#112233", "#445566"), "#445566");
});

test("every role sits in exactly one group", () => {
  const grouped = roleGroups().flatMap((group) => group.roles);

  assert.deepEqual(grouped.toSorted(), THEME_ROLES.toSorted());
});

test("startTheme opens on the current appearance", () => {
  const none: never[] = [];

  assert.equal(startTheme({ kind: "light" }, none, true), LIGHT_THEME);
  assert.equal(startTheme({ kind: "dark" }, none, false), DARK_THEME);
  assert.equal(startTheme({ kind: "system" }, none, true), DARK_THEME);
  assert.equal(startTheme({ kind: "system" }, none, false), LIGHT_THEME);
  assert.equal(startTheme({ kind: "named", name: "gone" }, none, false), LIGHT_THEME);
  assert.equal(startTheme({ kind: "named", name: "light" }, [DARK_THEME], false), LIGHT_THEME);
});
