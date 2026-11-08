import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { createMockApi } from "../mock-api.ts";

async function projectIn(api: ReturnType<typeof createMockApi>): Promise<string> {
  const project = await api.createProject({
    project_id: uuidV7(),
    name: "site",
    default_harness: null,
  });

  assert.equal(project.kind, "ok");

  return project.kind === "ok" ? project.value.project.project_id : "";
}

test("a link-paired device cannot change worktree settings, env copy or new chats", async () => {
  const api = createMockApi({ stepDelayMs: 1, devices: { owner: false } });
  const projectId = await projectIn(api);
  const results = [
    await api.setWorktreeSettings({ idle_days: 3 }),
    await api.setEnvCopy(projectId, { paths: [".env"] }),
    await api.setNewChats(projectId, { start_in: "worktree", base: null }),
  ];

  for (const result of results) {
    assert.equal(result.kind, "rejected");
    assert.equal(result.kind === "rejected" && result.error.error, "owner_only");
  }
});

test("a guest can still read worktree settings", async () => {
  const api = createMockApi({ stepDelayMs: 1, devices: { owner: false } });

  assert.equal((await api.getWorktreeSettings()).kind, "ok");
});

test("an owner device changes worktree settings", async () => {
  const api = createMockApi({ stepDelayMs: 1, devices: { owner: true } });

  assert.equal((await api.setWorktreeSettings({ idle_days: 3 })).kind, "ok");
});
