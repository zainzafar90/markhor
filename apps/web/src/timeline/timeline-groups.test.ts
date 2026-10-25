import assert from "node:assert/strict";
import { test } from "node:test";

import { matchList } from "../find/find-matches.ts";
import { groupAt, hitGroups, markLabels, slotsFor } from "./timeline-groups.ts";

const GROUPS = [
  { ordinal: 1, turns: 2 },
  { ordinal: 21, turns: 2 },
  { ordinal: 40, turns: 1 },
];

test("an ordinal belongs to the last group starting at or before it", () => {
  assert.equal(groupAt(GROUPS, 0), 0);
  assert.equal(groupAt(GROUPS, 1), 0);
  assert.equal(groupAt(GROUPS, 20), 0);
  assert.equal(groupAt(GROUPS, 21), 1);
  assert.equal(groupAt(GROUPS, 99), 2);
});

test("find matches mark the groups that hold them", () => {
  assert.deepEqual([...hitGroups(GROUPS, matchList([3, 5, 44], [1, 1, 2]))], [0, 2]);
  assert.equal(hitGroups([], matchList([3], [1])).size, 0);
});

test("labels count prompts across groups and name a bookmarked group", () => {
  const marked = [
    { ordinal: 1, turns: 2 },
    { ordinal: 21, turns: 1, bookmarked: true },
    { ordinal: 30, turns: 3, bookmarked: true },
  ];

  assert.deepEqual(markLabels(marked), [
    "Prompts 1 to 2",
    "Prompt 3, bookmarked",
    "Prompts 4 to 6, bookmarked",
  ]);
});

test("a tall strip never asks for more than 400 slots, six pixels each", () => {
  assert.equal(slotsFor(600), 100);
  assert.equal(slotsFor(5), 0);
  assert.equal(slotsFor(10_000), 400);
});
