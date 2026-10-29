import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { createMockApi } from "../mock-api.ts";

test("mock creation honors the typed branch before returning and replays it", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const project = await api.createProject({
    project_id: uuidV7(),
    name: "site",
    default_harness: null,
  });

  assert.equal(project.kind, "ok");

  if (project.kind !== "ok") {
    return;
  }

  const body = {
    conversation_id: uuidV7(),
    project_id: project.value.project.project_id,
    mode: "worktree" as const,
    title: null,
    cwd: null,
    harness: null,
    branch: "fix/login",
  };
  const created = await api.createConversation(body);

  assert.equal(created.kind, "ok");

  const list = await api.listWorktrees(body.project_id);

  assert.equal(list.kind, "ok");

  if (list.kind === "ok") {
    assert.equal(list.value.worktrees[0]?.branch, "fix/login");
  }

  const replayed = await api.createConversation(body);

  assert.equal(replayed.kind === "ok" && replayed.value.replayed, true);

  const conflict = await api.createConversation({ ...body, branch: "fix/different" });

  assert.equal(conflict.kind === "rejected" && conflict.error.error, "conversation_id_conflict");

  const collision = await api.createConversation({ ...body, conversation_id: uuidV7() });

  assert.equal(collision.kind === "rejected" && collision.error.error, "invalid");
});
