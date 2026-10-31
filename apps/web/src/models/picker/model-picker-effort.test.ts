import assert from "node:assert/strict";
import { test } from "node:test";

import type { MenuItem } from "../../ui/menu.tsx";
import {
  effortChoices,
  effortLevel,
  effortOnTrigger,
  effortSegments,
  stopAt,
} from "./model-picker-effort.ts";
import { effortName } from "./model-picker-effort-names.ts";
import { pickerNotes } from "./model-picker-notes.ts";

function level(value: string): MenuItem {
  return { id: `effort:${value}`, label: value, run: () => undefined };
}

const NOTE: MenuItem = {
  id: "note",
  label: "Loading levels…",
  disabled: true,
  run: () => undefined,
};

test("effort levels become segments with short names", () => {
  const segments = effortSegments([level("default"), level("high"), level("xhigh")]);

  assert.deepEqual(segments, [
    { value: "default", label: "Default" },
    { value: "high", label: "High" },
    { value: "xhigh", label: "XHigh" },
  ]);
});

test("a model with no levels, or levels still loading, has no segments", () => {
  assert.equal(effortSegments([level("default"), NOTE]), null);
  assert.equal(effortSegments([level("default")]), null);
});

test("the trigger names a set level and stays quiet for default", () => {
  assert.equal(effortOnTrigger("xhigh"), "Extra High");
  assert.equal(effortOnTrigger("default"), null);
  assert.equal(effortChoices([level("default"), NOTE], "default"), null);
  assert.equal(effortChoices([level("default"), NOTE], "high")?.length, 2);
  assert.equal(effortName("medium"), "Medium");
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
    ["minimal", "low", "medium", "high", "xhigh", "max"].map(effortLevel),
    [1, 1, 2, 3, 4, 5],
  );
  assert.equal(effortLevel("future"), 3);
});
