import assert from "node:assert/strict";
import { test } from "node:test";

import { projectTarget, type ProjectPick } from "./deck-project-pick.ts";

const one: ProjectPick = { envKey: "mac", projectId: "p1", name: "one" };
const two: ProjectPick = { envKey: "mac", projectId: "p2", name: "two" };

test("a picked project is the target", () => {
  assert.equal(projectTarget([one, two], two), two);
});

test("with no pick the only project is the target", () => {
  assert.equal(projectTarget([one], null), one);
});

test("with no pick and several projects there is no target", () => {
  assert.equal(projectTarget([one, two], null), null);
  assert.equal(projectTarget([], null), null);
});
