import assert from "node:assert/strict";
import { test } from "node:test";

import { pinnedFirst, toggledPins } from "./sidebar-project-pins.ts";

test("toggle adds then removes a pin", () => {
  assert.deepEqual(toggledPins([], "a"), ["a"]);
  assert.deepEqual(toggledPins(["a", "b"], "a"), ["b"]);
});

test("pinned projects lead and keep their relative order", () => {
  const items = [{ key: "a" }, { key: "b" }, { key: "c" }, { key: "d" }];

  assert.deepEqual(
    pinnedFirst(items, ["c", "b"]).map((item) => item.key),
    ["b", "c", "a", "d"],
  );
});

test("no pins changes nothing", () => {
  const items = [{ key: "a" }, { key: "b" }];

  assert.deepEqual(pinnedFirst(items, []), items);
});
