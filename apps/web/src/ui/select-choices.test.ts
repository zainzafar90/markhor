import assert from "node:assert/strict";
import { test } from "node:test";

import { choiceItems, shownLabel, type SelectChoice } from "./select-choices.ts";

const choices: readonly SelectChoice<string>[] = [
  { value: "", label: "Default" },
  { value: "a", label: "Alpha", disabled: true },
];

test("the shown label follows the value, or is empty", () => {
  assert.equal(shownLabel(choices, "a"), "Alpha");
  assert.equal(shownLabel(choices, ""), "Default");
  assert.equal(shownLabel(choices, "zzz"), "");
});

test("items mark the value, keep disabled rows and pick the empty value", () => {
  const picked: string[] = [];
  const items = choiceItems(choices, "a", (value) => picked.push(value));

  assert.deepEqual(
    items.map((item) => item.checked),
    [false, true],
  );
  assert.equal(items[1]?.disabled, true);
  assert.notEqual(items[0]?.id, "");
  items[0]?.run();
  assert.deepEqual(picked, [""]);
});
