import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import { createMockApi, type MockApi } from "../mock-api.ts";

function value<T>(result: ApiResult<T>): T {
  assert.equal(result.kind, "ok", JSON.stringify(result));
  assert.ok(result.kind === "ok");
  return result.value;
}

function errorOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));
  return result.error.error;
}

async function worktreeChat(api: MockApi): Promise<{ chat: string; projectId: string }> {
  const project = value(
    await api.createProject({ project_id: uuidV7(), name: "site", default_harness: null }),
  ).project;
  const chat = uuidV7();
  const created = value(
    await api.createConversation({
      conversation_id: chat,
      title: "Hero",
      cwd: null,
      harness: null,
      project_id: project.project_id,
      mode: "worktree",
    }),
  );

  assert.ok(created.worktree_id);
  assert.match(created.cwd, /\.markhor-worktrees\//);
  return { chat, projectId: project.project_id };
}

function dirty(api: MockApi, chat: string): void {
  const worktree = [...api.server.journal.workspace.worktrees.values()].find(
    (each) => each.conversation_id === chat,
  );
  assert.ok(worktree);
  worktree.uncommitted = 1;
  api.server.journal.workspace.diffs.set(chat, [
    {
      path: "a.ts",
      old_path: null,
      status: "added",
      additions: 1,
      deletions: 0,
      patch: { kind: "text", text: "@@ -0,0 +1 @@\n+x\n" },
    },
  ]);
}

test("worktree mode needs a project; projectless chats have no git", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const body = { conversation_id: uuidV7(), title: null, cwd: null, harness: null };

  assert.equal(
    errorOf(await api.createConversation({ ...body, project_id: null, mode: "worktree" })),
    "invalid",
  );
  value(await api.createConversation({ ...body, project_id: null, mode: null }));
  assert.equal(errorOf(await api.getDiff(body.conversation_id)), "not_a_git_repo");
});

test("publish: nothing to commit, gh faults, then a PR on retry", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const { chat } = await worktreeChat(api);

  assert.equal(errorOf(await api.publish(chat, { message: null })), "no_changes");

  dirty(api, chat);
  api.server.journal.workspace.publishFault = "gh_logged_out";
  assert.equal(errorOf(await api.publish(chat, { message: null })), "gh_logged_out");

  api.server.journal.workspace.publishFault = "none";
  const published = value(await api.publish(chat, { message: null }));
  assert.match(published.pr_url ?? "", /\/pull\/1$/);
  assert.ok(published.published_repo_url);

  const again = value(await api.publish(chat, { message: null }));
  assert.equal(again.pr_number, published.pr_number);
  assert.equal(value(await api.getDiff(chat)).has_remote, true);
});

test("archive offers removal and keeps work with every reason", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const { chat, projectId } = await worktreeChat(api);
  dirty(api, chat);

  const archived = value(await api.archiveConversation(chat, { remove_worktree: true }));
  assert.deepEqual(archived.worktree?.outcome === "kept" && archived.worktree.reasons, [
    "uncommitted_changes",
    "not_merged",
  ]);

  const listed = value(await api.listWorktrees(projectId)).worktrees;
  assert.equal(listed[0]?.state, "abandoned");
  assert.equal(value(await api.listArchivedConversations()).conversations.length, 1);

  value(await api.unarchiveConversation(chat));
  assert.equal(value(await api.listWorktrees(null)).worktrees[0]?.state, "active");
  assert.equal(value(await api.unarchiveConversation(chat)).replayed, true);
});
