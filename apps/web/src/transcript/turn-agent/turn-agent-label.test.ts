import assert from "node:assert/strict";
import { test } from "node:test";

import type { ModelInfo } from "../../contract/agent/model-list-contract.ts";
import { sameTurnAgent, turnAgentLabel } from "./turn-agent-label.ts";

const LISTED: ModelInfo[] = [
  {
    id: "claude-opus-5-5",
    label: "Opus 5.5 (picker)",
    is_default: false,
    efforts: null,
    context_window: null,
    accepts_images: null,
  },
];

test("a known id reads as the picker names it", () => {
  assert.equal(
    turnAgentLabel({ harness: "claude", model: "claude-opus-5-5" }, [], LISTED),
    "Opus 5.5 (picker)",
  );
});

test("a claude id outside the list reads parsed", () => {
  assert.equal(turnAgentLabel({ harness: "claude", model: "claude-opus-5-5" }, []), "Opus 5.5");
});

test("an unknown id falls back to the agent", () => {
  assert.equal(turnAgentLabel({ harness: "codex", model: "mystery" }, [], LISTED), "Codex");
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
