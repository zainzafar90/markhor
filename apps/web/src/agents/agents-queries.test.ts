import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import type { AgentCliList } from "../contract/agent/agent-cli-contract.ts";
import { agentCardQuery, agentsQuery } from "./agents-queries.ts";

const session = { environment: { key: "a" } } as AppSession;

test("settings and the composer notice share one list entry", () => {
  assert.deepEqual(agentCardQuery(session).queryKey, agentsQuery(session).queryKey);
});

test("a settings refresh is what the notice reads", () => {
  const client = new QueryClient();
  const fresh: AgentCliList = { environment_id: "e", agents: [] };

  client.setQueryData(agentCardQuery(session).queryKey, fresh);

  assert.equal(client.getQueryData(agentsQuery(session).queryKey), fresh);
  client.clear();
});
