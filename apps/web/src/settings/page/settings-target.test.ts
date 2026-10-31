import assert from "node:assert/strict";
import { test } from "node:test";

import { pickProject, pickServer } from "./settings-target.ts";

const servers = [{ key: "a" }, { key: "b" }];
const projects = [{ project_id: "p1" }, { project_id: "p2" }];

test("no named server opens the first live one", () => {
  assert.deepEqual(pickServer(servers, null, null), { kind: "found", server: servers[0] });
});

test("the picked server wins over the linked one", () => {
  assert.deepEqual(pickServer(servers, "b", "a"), { kind: "found", server: servers[1] });
});

test("a named server that is gone is unavailable, never swapped", () => {
  assert.deepEqual(pickServer(servers, null, "gone"), { kind: "unavailable" });
});

test("no servers at all is its own state", () => {
  assert.deepEqual(pickServer([], null, null), { kind: "none" });
});

test("no named project opens the first, an empty list says none", () => {
  assert.deepEqual(pickProject(projects, false, null), { kind: "found", project: projects[0] });
  assert.deepEqual(pickProject([], false, null), { kind: "none" });
});

test("a named project past the loaded pages asks for more", () => {
  assert.deepEqual(pickProject(projects, true, "p9"), { kind: "more" });
});

test("a named project missing after every page is unavailable", () => {
  assert.deepEqual(pickProject(projects, false, "p9"), { kind: "unavailable" });
  assert.deepEqual(pickProject(projects, false, "p2"), { kind: "found", project: projects[1] });
});
