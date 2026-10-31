import assert from "node:assert/strict";
import { test } from "node:test";

import type { MenuItem } from "../../ui/menu.tsx";
import { effortChoices, effortOnTrigger, effortSegments } from "./model-picker-effort.ts";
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
  const items = [level("default"), level("high"), level("xhigh")];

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
