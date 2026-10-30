import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "../theme/theme-builtins.ts";
import {
  choiceKey,
  chosenIndex,
  ROUNDNESS_OPTIONS,
  themeOptions,
} from "./onboarding-look-model.ts";

const DUSK = { ...DARK_THEME, name: "dusk", label: "Dusk" };
const MARKHOR = { ...DARK_THEME, name: "markhor", label: "Markhor" };

test("the theme options lead with Markhor, then system, Paper, Night, Dusk", () => {
  const labels = themeOptions([DUSK, MARKHOR]).map((option) => option.label);

  assert.deepEqual(labels, ["Markhor", "System", "Paper", "Night", "Dusk"]);
});

test("each option applies the choice the theme store knows", () => {
  const choices = themeOptions([DUSK]).map((option) => option.choice);

  assert.deepEqual(choices, [
    { kind: "system" },
    { kind: "light" },
    { kind: "dark" },
    { kind: "named", name: "dusk" },
  ]);
});

test("the system option shows the Deck split between dark and light", () => {
  const [system] = themeOptions([]);

  assert.equal(system?.shows.kind, "split");
});

test("a saved choice finds its option, and an unlisted theme finds none", () => {
  const options = themeOptions([DUSK]);

  assert.equal(chosenIndex(options, choiceKey({ kind: "dark" })), 2);
  assert.equal(chosenIndex(options, choiceKey({ kind: "named", name: "dusk" })), 3);
  assert.equal(chosenIndex(options, choiceKey({ kind: "named", name: "gone" })), -1);
});

test("three roundness options in the order the setting lists them", () => {
  assert.deepEqual(
    ROUNDNESS_OPTIONS.map((option) => option.value),
    ["sharp", "soft", "round"],
  );
});
