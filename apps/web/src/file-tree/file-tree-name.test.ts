import assert from "node:assert/strict";
import { test } from "node:test";

import { splitName, treeNotes } from "./file-tree-name.ts";

test("a short name stays whole", () => {
  assert.deepEqual(splitName("main.rs"), { head: "main.rs", tail: "" });
});

test("a long name keeps its ending visible so the extension survives the cut", () => {
  const split = splitName("a-very-long-component-name.test.tsx");

  assert.equal(split.head + split.tail, "a-very-long-component-name.test.tsx");
  assert.ok(split.tail.endsWith(".tsx"));
  assert.ok(split.tail.length <= 12);
});

test("a cut list says so and points at search", () => {
  const notes = treeNotes({ truncated: true, count: 25_000, source: "git", ageSeconds: 3 });

  assert.ok(notes.cut?.startsWith("Showing 25,000 files"));
  assert.ok(notes.cut?.includes("Search finds the rest"));
});

test("a full git list has no cut note and no walk note", () => {
  const notes = treeNotes({ truncated: false, count: 10, source: "git", ageSeconds: 3 });

  assert.equal(notes.cut, null);
  assert.equal(notes.walk, null);
});

test("outside git the footer says what the walk skips", () => {
  const notes = treeNotes({ truncated: false, count: 10, source: "walk", ageSeconds: 3 });

  assert.ok(notes.walk?.includes("not a git folder"));
});

test("the age reads in plain words", () => {
  assert.equal(
    treeNotes({ truncated: false, count: 1, source: "git", ageSeconds: 4 }).age,
    "Updated just now",
  );
  assert.equal(
    treeNotes({ truncated: false, count: 1, source: "git", ageSeconds: 90 }).age,
    "Updated 1 min ago",
  );
  assert.equal(
    treeNotes({ truncated: false, count: 1, source: "git", ageSeconds: 7_200 }).age,
    "Updated 2 h ago",
  );
});
