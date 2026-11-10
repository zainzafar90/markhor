import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME, LIGHT_THEME } from "../theme-builtins.ts";
import { familyOfHex, isThemeFamily, themeFamily } from "./theme-family.ts";
import { groupByFamily } from "./theme-family-groups.ts";

test("hues land in their colour family", () => {
  assert.equal(familyOfHex("#d03020"), "Red");
  assert.equal(familyOfHex("#e07a10"), "Orange");
  assert.equal(familyOfHex("#d0b010"), "Yellow");
  assert.equal(familyOfHex("#20a040"), "Green");
  assert.equal(familyOfHex("#0a7563"), "Teal");
  assert.equal(familyOfHex("#2060d0"), "Blue");
  assert.equal(familyOfHex("#7040c0"), "Purple");
  assert.equal(familyOfHex("#d03090"), "Pink");
  assert.equal(familyOfHex("#ff0000"), "Red");
});

test("grey and unreadable colours are neutral", () => {
  assert.equal(familyOfHex("#808080"), "Neutral");
  assert.equal(familyOfHex("#7a7f80"), "Neutral");
  assert.equal(familyOfHex("not a colour"), "Neutral");
});

test("a theme takes the family of its accent", () => {
  assert.equal(themeFamily(LIGHT_THEME), "Teal");
  assert.equal(themeFamily(DARK_THEME), familyOfHex(DARK_THEME.colors["accent-tint"]));
});

test("family names are validated", () => {
  assert.equal(isThemeFamily("Blue"), true);
  assert.equal(isThemeFamily("Mauve"), false);
});

test("themes group under families in fixed order", () => {
  const groups = groupByFamily([DARK_THEME, LIGHT_THEME]);

  assert.equal(groups.flatMap((group) => group.themes).length, 2);
  assert.ok(groups.every((group) => group.themes.every((t) => themeFamily(t) === group.family)));
  assert.deepEqual(groupByFamily([]), []);
});
