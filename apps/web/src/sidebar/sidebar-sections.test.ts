import assert from "node:assert/strict";
import { test } from "node:test";

import {
  addSection,
  assignProject,
  bucketProjects,
  cleanName,
  MAX_SECTIONS,
  moveSection,
  nameProblem,
  parseSections,
  removeSection,
  renameSection,
  sectionOf,
} from "./sidebar-sections.ts";

const two = [
  { id: "a", name: "Work", projects: ["p1"] },
  { id: "b", name: "Play", projects: ["p2"] },
];

test("parse keeps valid sections, drops junk and duplicate projects", () => {
  const raw = JSON.stringify([...two, { id: "c", name: "Dup", projects: ["p1", "p3"] }, 5]);

  assert.deepEqual(
    parseSections(raw).map((s) => s.projects),
    [["p1"], ["p2"], ["p3"]],
  );
  assert.deepEqual(parseSections("not json"), []);
  assert.deepEqual(parseSections(null), []);
});

test("names are cleaned and checked", () => {
  assert.equal(cleanName("  a\u0000  b\n"), "a b");
  assert.equal(cleanName("x".repeat(99)).length, 40);
  assert.match(nameProblem(two, "  ", "") ?? "", /name/);
  assert.match(nameProblem(two, "work", "") ?? "", /already/);
  assert.equal(nameProblem(two, "work", "a"), null);
});

test("add picks a fresh name and stops at the cap", () => {
  const first = addSection([], "x");
  const second = addSection(first, "y");

  assert.deepEqual(
    second.map((s) => s.name),
    ["New section", "New section 2"],
  );

  const full = Array.from({ length: MAX_SECTIONS }, (_, n) => ({
    id: `${n}`,
    name: `S${n}`,
    projects: [],
  }));

  assert.equal(addSection(full, "z").length, MAX_SECTIONS);
});

test("rename refuses a taken name; remove frees its projects", () => {
  assert.equal(renameSection(two, "a", "Play")[0]?.name, "Work");
  assert.equal(renameSection(two, "a", " Home ")[0]?.name, "Home");
  assert.deepEqual(bucketProjects([{ key: "p1" }], removeSection(two, "a")).at(-1)?.projects, [
    { key: "p1" },
  ]);
});

test("assign moves a project between sections or out", () => {
  const moved = assignProject(two, "p1", "b");

  assert.equal(sectionOf(moved, "p1"), "b");
  assert.equal(sectionOf(assignProject(moved, "p1", null), "p1"), null);
});

test("moveSection reorders by id and ignores unknown ids", () => {
  assert.deepEqual(
    moveSection(two, "b", "a", "before").map((s) => s.id),
    ["b", "a"],
  );
  assert.deepEqual(
    moveSection(two, "zz", "a", "before").map((s) => s.id),
    ["a", "b"],
  );
});

test("buckets list sections in order then the rest, keeping project order", () => {
  const projects = ["p3", "p2", "p1"].map((key) => ({ key }));
  const buckets = bucketProjects(projects, two);

  assert.deepEqual(
    buckets.map((b) => b.projects.map((p) => p.key)),
    [["p1"], ["p2"], ["p3"]],
  );
  assert.equal(buckets.at(-1)?.section, null);
});

test("empty and duplicate section ids are dropped on read", () => {
  const raw = JSON.stringify([
    { id: "", name: "Blank", projects: [] },
    { id: "a", name: "First", projects: [] },
    { id: "a", name: "Again", projects: [] },
  ]);

  assert.deepEqual(
    parseSections(raw).map((s) => s.name),
    ["First"],
  );
});
