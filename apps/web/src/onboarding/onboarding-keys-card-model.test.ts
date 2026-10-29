import assert from "node:assert/strict";
import { test } from "node:test";

import { jumpCap, keyRows } from "./onboarding-keys-card-model.ts";

const hint = (cap: string) => ({ cap, aria: cap });

test("the first jump key stands for one to six", () => {
  assert.equal(jumpCap(hint("⌘1")), "⌘1–6");
  assert.equal(jumpCap(hint("Ctrl+1")), "Ctrl+1–6");
});

test("the four keys read from the live bindings, in order", () => {
  const rows = keyRows({ jump: hint("⌘1"), nextUp: hint("⌘J"), palette: hint("⌘K") });

  assert.deepEqual(
    rows.map((row) => row.cap),
    ["⌘1–6", "⌘J", "Space", "⌘K"],
  );
});

test("a key the user unassigned is left out, never shown as a dead hint", () => {
  const rows = keyRows({ jump: hint("⌘1"), nextUp: null, palette: null });

  assert.deepEqual(
    rows.map((row) => row.what),
    ["Open a Deck card", "Peek at a card"],
  );
});
