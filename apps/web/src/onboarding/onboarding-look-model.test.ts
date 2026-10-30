import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "../theme/theme-builtins.ts";
import {
  choiceKey,
  chosenIndex,
  ROUNDNESS_OPTIONS,
  themeOptions,
} from "./onboarding-look-model.ts";

const MARKHOR = { ...DARK_THEME, name: "markhor", label: "Markhor" };

test("setup offers three looks: Markhor, System and Paper", () => {
  const labels = themeOptions([MARKHOR]).map((option) => option.label);

  assert.deepEqual(labels, ["Markhor", "System", "Paper"]);
});

test("each option applies the choice the theme store knows", () => {
  const choices = themeOptions([MARKHOR]).map((option) => option.choice);

  assert.deepEqual(choices, [
    { kind: "named", name: "markhor" },
    { kind: "system" },
    { kind: "light" },
  ]);
});

test("the system option shows the Deck split between dark and light", () => {
  const [system] = themeOptions([]);

  assert.equal(system?.shows.kind, "split");
});

test("a saved choice finds its option, and an unlisted theme finds none", () => {
  const options = themeOptions([MARKHOR]);

  assert.equal(chosenIndex(options, choiceKey({ kind: "light" })), 2);
  assert.equal(chosenIndex(options, choiceKey({ kind: "named", name: "markhor" })), 0);
  assert.equal(chosenIndex(options, choiceKey({ kind: "dark" })), -1);
});

test("three roundness options in the order the setting lists them", () => {
  assert.deepEqual(
    ROUNDNESS_OPTIONS.map((option) => option.value),
    ["sharp", "soft", "round"],
  );
});
