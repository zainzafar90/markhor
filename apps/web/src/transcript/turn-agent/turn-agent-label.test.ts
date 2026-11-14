import assert from "node:assert/strict";
import { test } from "node:test";

import { sameTurnAgent, turnAgentLabel } from "./turn-agent-label.ts";

test("the recorded model names the turn", () => {
  assert.equal(turnAgentLabel({ harness: "claude", model: "opus-4-5" }, []), "opus-4-5");
});

test("without a model the agent names the turn", () => {
  assert.equal(turnAgentLabel({ harness: "claude" }, []), "Claude");
});

test("turn agents compare by harness, ACP agent and model", () => {
  assert.ok(sameTurnAgent(null, null));
  assert.ok(sameTurnAgent({ harness: "codex", model: "m" }, { harness: "codex", model: "m" }));
  assert.ok(!sameTurnAgent({ harness: "codex" }, { harness: "codex", model: "m" }));
  assert.ok(!sameTurnAgent(null, { harness: "codex" }));
});
