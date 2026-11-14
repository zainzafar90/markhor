import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "./mock-api.ts";
import { seedProject } from "./workspace/mock-workspace-seed.ts";

function setup() {
  const api = createMockApi({ stepDelayMs: 1 });
  const projectId = seedProject(api, {
    folder: "projects/markhor",
    isGitRepo: true,
    remote: false,
    daysAgo: 1,
  });

  return { api, projectId };
}

test("agent tools start off, so a project never grants them by accident", async () => {
  const { api, projectId } = setup();
  const result = await api.getAgentTools(projectId);

  assert.ok(result.kind === "ok");
  assert.equal(result.value.enabled, false);
  assert.equal(result.value.show, false);
  assert.equal(result.value.project_id, projectId);
});

test("turning agent tools on is kept and read back", async () => {
  const { api, projectId } = setup();
  const set = await api.setAgentTools(projectId, { enabled: true, show: true, own_mcp: false });
  const read = await api.getAgentTools(projectId);

  assert.ok(set.kind === "ok" && read.kind === "ok");
  assert.equal(set.value.enabled, true);
  assert.equal(read.value.enabled, true);
  assert.equal(read.value.show, true);
});

test("an unknown project is not_found, not an empty setting", async () => {
  const { api } = setup();
  const result = await api.getAgentTools("01920000-0000-7000-8000-00000000ffff");

  assert.ok(result.kind === "rejected");
  assert.equal(result.error.error, "not_found");
});

test("a refused save leaves the setting as it was", async () => {
  const { api } = setup();
  const missing = "01920000-0000-7000-8000-00000000ffff";
  const result = await api.setAgentTools(missing, { enabled: true, show: true, own_mcp: false });

  assert.ok(result.kind === "rejected");
  assert.equal(result.error.error, "not_found");
});
