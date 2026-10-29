import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import { refreshWorktreeAction } from "./worktree-action-refresh.ts";

test("worktree actions refresh affected lists and chat Git without unrelated reads", async () => {
  const client = new QueryClient();
  const keys = [
    ["env", "mac", "worktrees", "all"],
    ["env", "mac", "worktrees", "project"],
    ["env", "mac", "worktree-reusable", "project"],
    ["env", "mac", "conversations"],
    ["env", "mac", "git-status", "chat"],
    ["env", "mac", "git-branches", "chat", ""],
    ["env", "mac", "worktree-setup", "chat"],
  ];
  const untouched = [
    ["env", "mac", "worktrees", "other-project"],
    ["env", "mac", "git-status", "other-chat"],
    ["env", "mac", "timeline", "chat"],
    ["env", "mac", "pr", "project", "list"],
    ["env", "vps", "worktrees", "all"],
    ["env", "mac", "projects", "", 1],
  ];

  try {
    for (const key of [...keys, ...untouched]) {
      client.setQueryData(key, {});
    }

    await refreshWorktreeAction(client, "mac", { projectId: "project", conversationId: "chat" });

    for (const key of keys) {
      assert.equal(client.getQueryState(key)?.isInvalidated, true, key.join("/"));
    }

    for (const key of untouched) {
      assert.equal(client.getQueryState(key)?.isInvalidated, false, key.join("/"));
    }
  } finally {
    client.clear();
  }
});

test("settings and env copy saves refresh only their settings query", async () => {
  const client = new QueryClient();
  const settings = ["env", "mac", "worktree-settings"];
  const copy = ["env", "mac", "worktree-env-copy", "project"];
  const git = ["env", "mac", "git-status", "chat"];

  try {
    for (const key of [settings, copy, git]) {
      client.setQueryData(key, {});
    }

    await refreshWorktreeAction(client, "mac", { settings: true });
    assert.equal(client.getQueryState(settings)?.isInvalidated, true);
    assert.equal(client.getQueryState(copy)?.isInvalidated, false);
    await refreshWorktreeAction(client, "mac", { envCopy: "project" });
    assert.equal(client.getQueryState(copy)?.isInvalidated, true);
    assert.equal(client.getQueryState(git)?.isInvalidated, false);
  } finally {
    client.clear();
  }
});

test("cleanup refresh finds the removed worktree's project and every attached chat", async () => {
  const client = new QueryClient();
  const keys = [
    ["env", "mac", "worktrees", "project"],
    ["env", "mac", "conversations"],
    ["env", "mac", "git-status", "original"],
    ["env", "mac", "git-status", "reused"],
  ];
  const unrelated = ["env", "mac", "git-status", "unrelated"];

  try {
    client.setQueryData(keys[0]!, {
      worktrees: [{ worktree_id: "w", conversation_id: "original", project_id: "project" }],
    });
    client.setQueryData(keys[1]!, [
      { conversation_id: "original", worktree_id: "w", project_id: "project" },
      { conversation_id: "reused", worktree_id: "w", project_id: "project" },
    ]);

    for (const key of [...keys.slice(2), unrelated]) {
      client.setQueryData(key, {});
    }

    await refreshWorktreeAction(client, "mac", {
      cleanup: {
        environment_id: "e",
        dry_run: false,
        removed: [{ worktree_id: "w", branch: "b", path: "/w", reason: "idle", size_bytes: 0 }],
        kept: [],
      },
    });

    for (const key of keys) {
      assert.equal(client.getQueryState(key)?.isInvalidated, true, key.join("/"));
    }

    assert.equal(client.getQueryState(unrelated)?.isInvalidated, false);
  } finally {
    client.clear();
  }
});
