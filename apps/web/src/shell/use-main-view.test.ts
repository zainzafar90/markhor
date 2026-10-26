import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMainView } from "./use-main-view.ts";

test("usage links name their server, so one without it opens chat", () => {
  assert.deepEqual(parseMainView("usage\nmac\n"), { kind: "usage", envKey: "mac" });
  assert.deepEqual(parseMainView("usage\n\n"), { kind: "chat" });
});

test("schedule links name their server, so one without it opens chat", () => {
  assert.deepEqual(parseMainView("schedule\nmac\n"), { kind: "schedule", envKey: "mac" });
  assert.deepEqual(parseMainView("schedule\n\n"), { kind: "chat" });
});

test("a PR list link names its server and project, so one without either opens chat", () => {
  assert.deepEqual(parseMainView("prs\nmac\nproj-1"), {
    kind: "prs",
    envKey: "mac",
    projectId: "proj-1",
  });
  assert.deepEqual(parseMainView("prs\nmac\n"), { kind: "chat" });
  assert.deepEqual(parseMainView("prs\n\nproj-1"), { kind: "chat" });
});
