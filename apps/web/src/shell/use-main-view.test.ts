import assert from "node:assert/strict";
import { test } from "node:test";

import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { settingsEntryView } from "./use-settings-entry.ts";
import { changeBaseView, parseMainView, settingsView } from "./use-main-view.ts";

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

test("a settings link names a section, or none for the list", () => {
  assert.deepEqual(parseMainView("settings\n\n\n\nworktrees"), settingsView("worktrees"));
  assert.deepEqual(parseMainView("settings\n\n\n\n"), settingsView(null));
  assert.deepEqual(parseMainView("settings\n\n\n\nnope"), settingsView(null));
});

test("a settings link can name a server and a project", () => {
  assert.deepEqual(
    parseMainView("settings\nmac\nproj-1\n\nworktrees"),
    settingsView("worktrees", { envKey: "mac", projectId: "proj-1" }),
  );
});

test("old connections and agents links land on their settings section", () => {
  assert.deepEqual(parseMainView("connections\n\n\n"), settingsView("servers"));
  assert.deepEqual(parseMainView("agents\nmac\n"), settingsView("agents", { envKey: "mac" }));
  assert.deepEqual(parseMainView("agents\n\n"), settingsView("agents"));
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

const failedCreation: CreationState = {
  kind: "failed",
  message: "gone is not a branch or commit here",
  envKey: "env-1",
  harness: null,
  projectId: "p1",
  mode: "worktree",
};

test("a failed worktree chat links to that project's worktree settings", () => {
  assert.deepEqual(
    changeBaseView(failedCreation, null),
    settingsView("worktrees", { envKey: "env-1", projectId: "p1" }),
  );
});

test("only a failed worktree chat in a project gets the change-base link", () => {
  assert.equal(changeBaseView({ ...failedCreation, mode: "in_folder" }, "worktree"), null);
  assert.equal(changeBaseView({ ...failedCreation, projectId: null }, "worktree"), null);
  assert.equal(changeBaseView({ ...failedCreation, kind: "creating" }, "worktree"), null);
});

test("an ordinary New chat (mode null) gets the link only when the saved default is a worktree", () => {
  const ordinary = { ...failedCreation, mode: null };

  assert.deepEqual(
    changeBaseView(ordinary, "worktree"),
    settingsView("worktrees", { envKey: "env-1", projectId: "p1" }),
  );
  assert.equal(changeBaseView(ordinary, "in_folder"), null);
  assert.equal(changeBaseView(ordinary, null), null);
});

test("settings opens on the open chat's server and project", () => {
  assert.deepEqual(
    settingsEntryView("env-a", "proj-1"),
    settingsView(null, { envKey: "env-a", projectId: "proj-1" }),
  );
  assert.deepEqual(settingsEntryView(null, null), settingsView(null));
});
