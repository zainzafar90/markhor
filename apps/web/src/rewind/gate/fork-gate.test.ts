import assert from "node:assert/strict";
import test from "node:test";

import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";
import { agentCanFork } from "./fork-gate.ts";

const agent = (fork: boolean): AcpAgent => ({
  id: "hermes",
  label: "Hermes",
  capabilities: { steer: false, fork, model_in_place: false },
});

test("an ACP agent's own fork flag decides", () => {
  assert.equal(agentCanFork(agent(false)), false);
  assert.equal(agentCanFork(agent(true)), true);
});

test("no flag known offers fork", () => {
  assert.equal(agentCanFork(undefined), true);
  assert.equal(agentCanFork({ id: "hermes", label: "Hermes" }), true);
});
