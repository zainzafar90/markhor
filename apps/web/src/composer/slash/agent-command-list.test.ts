import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCommandsReply } from "../../contract/agent/agent-commands-contract.ts";
import { agentCommandList } from "./agent-command-list.ts";

test("failed refresh warns that cached agent commands are stale", () => {
  const reply: AgentCommandsReply = {
    environment_id: "test",
    harness: "claude",
    fetched_at: null,
    commands: [],
    problem: null,
  };
  const view = agentCommandList(reply, new Error("offline"));

  assert.match(view.note ?? "", /out of date.*offline/i);
  assert.equal(view.commands, reply.commands);
});
