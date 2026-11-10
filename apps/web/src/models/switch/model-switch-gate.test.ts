import assert from "node:assert/strict";
import test from "node:test";

import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";
import { CANNOT_SWITCH_LIVE, modelSwitchBlock } from "./model-switch-gate.ts";

const agent = (model_in_place: boolean): AcpAgent => ({
  id: "hermes",
  label: "Hermes",
  capabilities: { steer: true, fork: true, model_in_place },
});

test("a running turn on an agent without live model change blocks the picker", () => {
  assert.equal(modelSwitchBlock(true, agent(false)), CANNOT_SWITCH_LIVE);
});

test("idle chats, capable agents and unknown flags stay open", () => {
  assert.equal(modelSwitchBlock(false, agent(false)), null);
  assert.equal(modelSwitchBlock(true, agent(true)), null);
  assert.equal(modelSwitchBlock(true, undefined), null);
  assert.equal(modelSwitchBlock(true, { id: "hermes", label: "Hermes" }), null);
});
