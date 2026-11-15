import assert from "node:assert/strict";
import { test } from "node:test";

import { ago, env, NONE, NOW, project } from "../sidebar-groups-fixture.ts";
import { sidebarGroups } from "../sidebar-groups.ts";
import { sidebarItems } from "../sidebar-items.ts";
import { sectionFoldKey } from "./sidebar-project-items.ts";

const a = project("1", ago(3_000));
const b = project("2", ago(2_000));
const c = project("3", ago(1_000));
const groups = sidebarGroups([env({ projects: [a, b, c] })], NONE, NOW, 10);
const sections = [
  {
    id: "s",
    name: "Work",
    projects: [groups.projects.find((g) => g.project.name === "p2")?.key ?? ""],
  },
];

function lines(collapsed: string[] = []): string[] {
  const folds = { collapsed: new Set(collapsed), shelvedOpen: new Set<string>() };

  return sidebarItems(groups, folds, sections)
    .filter((item) => item.kind === "section" || item.kind === "project")
    .map((item) => (item.kind === "section" ? `section:${item.count}` : item.group.project.name));
}

test("sections lead and hold their projects; others follow", () => {
  assert.deepEqual(lines(), ["section:1", "p2", "p3", "p1"]);
});

test("a collapsed section hides its projects and the fold is remembered by key", () => {
  assert.deepEqual(lines([sectionFoldKey("s")]), ["section:1", "p3", "p1"]);
});

test("move neighbours stay inside the section", () => {
  const heads = sidebarItems(groups, { collapsed: new Set(), shelvedOpen: new Set() }, sections);
  const inside = heads.find((item) => item.kind === "project" && item.group.project.name === "p2");

  assert.deepEqual(inside?.kind === "project" ? inside.move : null, { up: null, down: null });
});
