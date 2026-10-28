import assert from "node:assert/strict";
import { test } from "node:test";

import { shareTurnChoices } from "./share-turn-choices.ts";

test("grouped export choices identify the exact first turn selected and the group range", () => {
  const choices = shareTurnChoices({
    environment_id: "env",
    turns: 5,
    last_ordinal: 30,
    groups: [
      { ordinal: 10, turns: 3 },
      { ordinal: 30, turns: 2 },
    ],
  });

  assert.deepEqual(choices, [
    { ordinal: 10, label: "Turn 1 · first of turns 1–3", grouped: true },
    { ordinal: 30, label: "Turn 4 · first of turns 4–5", grouped: true },
  ]);
});

test("individual export choices retain their exact turn number and ordinal", () => {
  assert.deepEqual(
    shareTurnChoices({
      environment_id: "env",
      turns: 2,
      last_ordinal: 20,
      groups: [
        { ordinal: 10, turns: 1 },
        { ordinal: 20, turns: 1 },
      ],
    }),
    [
      { ordinal: 10, label: "Turn 1", grouped: false },
      { ordinal: 20, label: "Turn 2", grouped: false },
    ],
  );
});
