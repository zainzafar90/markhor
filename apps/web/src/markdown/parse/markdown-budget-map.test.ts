import assert from "node:assert/strict";
import { test } from "node:test";

import { createBudgetMap } from "./markdown-budget-map.ts";

test("the oldest entries go first when the byte budget is passed", () => {
  const map = createBudgetMap<string>(25);

  map.set("a", "A", 10);
  map.set("b", "B", 10);
  map.set("c", "C", 10);

  assert.equal(map.get("a"), undefined);
  assert.equal(map.get("c"), "C");
  assert.equal(map.usedBytes(), 20);
});

test("a touched entry outlives an untouched older one", () => {
  const map = createBudgetMap<string>(25);

  map.set("a", "A", 10);
  map.set("b", "B", 10);
  map.touch("a");
  map.set("c", "C", 10);

  assert.equal(map.get("a"), "A");
  assert.equal(map.get("b"), undefined);
});

test("an entry over the whole budget is not kept and drops its old copy", () => {
  const map = createBudgetMap<string>(10);

  map.set("a", "A", 5);
  map.set("a", "big", 50);

  assert.equal(map.get("a"), undefined);
  assert.equal(map.usedBytes(), 0);
});

test("replacing a key frees its old bytes and reports the drop", () => {
  const dropped: string[] = [];
  const map = createBudgetMap<string>(100, (key, value) => dropped.push(`${key}:${value}`));

  map.set("a", "one", 10);
  map.set("a", "two", 30);

  assert.equal(map.usedBytes(), 30);
  assert.deepEqual(dropped, ["a:one"]);
});

test("keepOnly drops what no longer matches", () => {
  const map = createBudgetMap<string>(100);

  map.set("a", "x", 10);
  map.set("b", "y", 10);
  map.keepOnly((value) => value === "y");

  assert.equal(map.size(), 1);
  assert.equal(map.usedBytes(), 10);
});
