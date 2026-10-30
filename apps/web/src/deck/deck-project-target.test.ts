import assert from "node:assert/strict";
import { test } from "node:test";

import { projectOfChat, projectTarget, type ProjectPick } from "./deck-project-pick.ts";

const one: ProjectPick = { envKey: "mac", projectId: "p1", name: "one" };
const two: ProjectPick = { envKey: "mac", projectId: "p2", name: "two" };

test("a picked project is the target", () => {
  assert.equal(projectTarget([one, two], two, one), two);
});

test("the open chat's project is the target when nothing is picked", () => {
  assert.equal(projectTarget([one, two], null, two), two);
  assert.equal(projectOfChat([one, two], { envKey: "mac", projectId: "p2" }), two);
  assert.equal(projectOfChat([one, two], { envKey: "vps", projectId: "p2" }), null);
  assert.equal(projectOfChat([one, two], undefined), null);
});

test("with no pick the only project is the target", () => {
  assert.equal(projectTarget([one], null, null), one);
});

test("with no pick and several projects there is no target", () => {
  assert.equal(projectTarget([one, two], null, null), null);
  assert.equal(projectTarget([], null, null), null);
});
