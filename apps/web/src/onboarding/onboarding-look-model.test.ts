import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "../theme/theme-builtins.ts";
import { DEFAULT_THEME_NAME } from "../theme/theme-choice.ts";
import { choiceKey, lookOptions } from "./onboarding-look-model.ts";

const MARKHOR = { ...DARK_THEME, name: DEFAULT_THEME_NAME, label: "Markhor" };
const OTHER = { ...DARK_THEME, name: "other", label: "Other" };

test("setup offers three looks: Markhor, System and Paper", () => {
  const labels = lookOptions([OTHER, MARKHOR]).map((option) => option.label);

  assert.deepEqual(labels, ["Markhor", "System", "Paper"]);
});

test("each option applies the choice the theme store knows", () => {
  const choices = lookOptions([MARKHOR]).map((option) => option.choice);

  assert.deepEqual(choices, [
    { kind: "named", name: DEFAULT_THEME_NAME },
    { kind: "system" },
    { kind: "light" },
  ]);
});

test("a choice keys the same whichever way it is read", () => {
  assert.equal(choiceKey({ kind: "named", name: "x" }), "named:x");
  assert.equal(choiceKey({ kind: "system" }), "system");
  assert.equal(choiceKey({ kind: "light" }), "light");
});

test("without the Markhor theme only the other two looks are offered", () => {
  assert.deepEqual(
    lookOptions([]).map((option) => option.key),
    ["system", "light"],
  );
});
