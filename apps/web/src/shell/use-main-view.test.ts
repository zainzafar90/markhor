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

test("agents links name their server, so one without it opens chat", () => {
  assert.deepEqual(parseMainView("agents\nmac\n"), { kind: "agents", envKey: "mac" });
  assert.deepEqual(parseMainView("agents\n\n"), { kind: "chat" });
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

test("the connections page needs no server, so its link opens it as it is", () => {
  assert.deepEqual(parseMainView("connections\n\n\n"), { kind: "connections" });
});

test("a compare link names its server and group, so one without either opens chat", () => {
  assert.deepEqual(parseMainView("compare\nmac\n\ngroup-1"), {
    kind: "compare",
    envKey: "mac",
    groupId: "group-1",
  });
  assert.deepEqual(parseMainView("compare\nmac\n\n"), { kind: "chat" });
  assert.deepEqual(parseMainView("compare\n\n\ngroup-1"), { kind: "chat" });
});

test("the away summary needs no server", () => {
  assert.deepEqual(parseMainView("away\n\n"), { kind: "away" });
});
