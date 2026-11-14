import assert from "node:assert/strict";
import { test } from "node:test";

import {
  effortLevel,
  effortLevels,
  effortOnTrigger,
  effortWord,
  stopAt,
} from "./model-picker-effort.ts";
import { effortName } from "./model-picker-effort-names.ts";
import { pickerNotes } from "./model-picker-notes.ts";

test("listed levels follow Default", () => {
  assert.deepEqual(effortLevels({ kind: "listed", efforts: ["high", "xhigh"] }, "default"), [
    "default",
    "high",
    "xhigh",
  ]);
});

test("a model with no levels, or levels still loading, has none", () => {
  assert.equal(effortLevels({ kind: "none" }, "default"), null);
  assert.equal(effortLevels({ kind: "loading" }, "default"), null);
});

test("an unlisted model still shows a saved level, so it can be reset", () => {
  assert.deepEqual(effortLevels({ kind: "none" }, "high"), ["default", "high"]);
});

test("the trigger names a set level and stays quiet for default", () => {
  assert.equal(effortOnTrigger("xhigh"), "Extra High");
  assert.equal(effortOnTrigger("default"), null);
  assert.equal(effortName("medium"), "Medium");
});

test("the trigger word: a level, Default when pickable, else none", () => {
  const levels = ["default", "low", "high"];

  assert.equal(effortWord("high", levels), "High");
  assert.equal(effortWord("default", levels), "Default");
  assert.equal(effortWord("default", null), null);
  assert.equal(effortWord("medium", null), "Medium");
});

test("notes: loading shows none, a failure offers retry, favourites do not", () => {
  const failed = { kind: "failed", message: "boom" } as const;

  assert.deepEqual(pickerNotes({ kind: "loading" }, null), []);
  assert.deepEqual(pickerNotes(failed, "Favourites unavailable: x"), [
    { text: "Models unavailable: boom", retry: true },
    { text: "Favourites unavailable: x", retry: false },
  ]);
});

test("the stop under the pointer holds at both ends of a drag", () => {
  assert.equal(stopAt(-40, 300, 6), 0);
  assert.equal(stopAt(0, 300, 6), 0);
  assert.equal(stopAt(19, 300, 6), 0);
  assert.equal(stopAt(160, 300, 6), 3);
  assert.equal(stopAt(281, 300, 6), 5);
  assert.equal(stopAt(900, 300, 6), 5);
});

test("the gauge rises with the effort and never reads empty", () => {
  assert.deepEqual(
    ["minimal", "low", "medium", "high", "xhigh", "max"].map((effort) => effortLevel(effort)),
    [1, 1, 2, 3, 4, 5],
  );
  assert.equal(effortLevel("future"), 3);
  assert.equal(effortLevel("ultra", ["high", "max", "ultra"]), 5);
  assert.equal(effortLevel("ultra"), 3);
});
