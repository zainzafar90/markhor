import assert from "node:assert/strict";
import { test } from "node:test";
import { QueryClient } from "@tanstack/react-query";

import { createMockApi } from "../mock/mock-api.ts";
import { seedProject } from "../mock/workspace/mock-workspace-seed.ts";
import type { ProjectAgentToolsReply } from "../contract/agent/agent-tools-contract.ts";
import { agentToolsKey } from "./agent-tools-queries.ts";
import { saveAgentTools } from "./agent-tools-save.ts";

const KEY = "test";

function setup() {
  const api = createMockApi({ stepDelayMs: 1 });
  const projectId = seedProject(api, {
    folder: "projects/markhor",
    isGitRepo: true,
    remote: false,
    daysAgo: 1,
  });
  const session = {
    api,
    environment: { key: KEY, label: "Test", current: true },
    reportUnauthorized: () => assert.fail("unexpected 401"),
  };

  return { session, projectId, client: new QueryClient() };
}

test("a saved switch lands in the cache the toggle reads", async () => {
  const { session, projectId, client } = setup();
  const problem = await saveAgentTools(session, client, projectId, {
    enabled: true,
    show: true,
    own_mcp: false,
  });
  const cached = client.getQueryData<ProjectAgentToolsReply>(agentToolsKey(KEY, projectId));

  assert.equal(problem, null);
  assert.equal(cached?.enabled, true);
  assert.equal(cached?.show, true);
});

test("a refused save shows its failure and leaves the cache untouched", async () => {
  const { session, client } = setup();
  const missing = "01920000-0000-7000-8000-00000000ffff";
  const problem = await saveAgentTools(session, client, missing, {
    enabled: true,
    show: false,
    own_mcp: false,
  });

  assert.match(problem ?? "", /Not found on this server/);
  assert.equal(client.getQueryData(agentToolsKey(KEY, missing)), undefined);
});
