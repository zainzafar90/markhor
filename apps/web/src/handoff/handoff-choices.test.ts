import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentModels } from "../contract/agent/model-list-contract.ts";
import { agentChoices, modelSources } from "./handoff-choices.ts";

const CODEX: AgentModels = {
  harness: "codex",
  source: "static",
  fetched_at: null,
  models: [
    {
      id: "default",
      label: "Default",
      is_default: false,
      efforts: null,
      context_window: null,
      accepts_images: null,
    },
    {
      id: "gpt-5.5",
      label: "GPT-5.5",
      is_default: true,
      efforts: null,
      context_window: null,
      accepts_images: null,
    },
  ],
  problem: null,
};

test("each enabled agent is listed once, in the server's order, with its picker name", () => {
  const choices = agentChoices({
    harnesses: ["claude", "codex"],
    acpAgents: [],
    models: {},
  });

  assert.deepEqual(
    choices.map((choice) => [choice.harness, choice.label]),
    [
      ["claude", "Claude Code"],
      ["codex", "Codex"],
    ],
  );
});

test("a loaded model list adds model rows without the agent's own default alias", () => {
  const [choice] = agentChoices({ harnesses: ["codex"], acpAgents: [], models: { codex: CODEX } });

  assert.deepEqual(choice?.models, [{ id: "gpt-5.5", label: "GPT-5.5" }]);
});

test("an unloaded or unknown model list adds none, so the agent is still picked by default", () => {
  const unknown = { ...CODEX, models: null };
  const [loaded] = agentChoices({
    harnesses: ["codex"],
    acpAgents: [],
    models: { codex: unknown },
  });
  const [missing] = agentChoices({ harnesses: ["codex"], acpAgents: [], models: {} });

  assert.deepEqual(loaded?.models, []);
  assert.deepEqual(missing?.models, []);
});

test("the ACP harness expands to one choice per configured agent", () => {
  const choices = agentChoices({
    harnesses: ["claude", "acp"],
    acpAgents: [
      { id: "hermes", label: "Hermes" },
      { id: "kimi", label: "Kimi" },
    ],
    models: {},
  });

  assert.deepEqual(
    choices.map((choice) => [choice.harness, choice.acp_agent, choice.label]),
    [
      ["claude", undefined, "Claude Code"],
      ["acp", "hermes", "Hermes"],
      ["acp", "kimi", "Kimi"],
    ],
  );
});

test("only opencode lists models per project folder", () => {
  const sources = modelSources(["claude", "opencode", "acp"], [{ id: "gem" }], "/work/app");

  assert.deepEqual(
    sources.map(({ harness, id, folder }) => [harness, id, folder]),
    [
      ["claude", null, null],
      ["opencode", null, "/work/app"],
      ["acp", "gem", null],
    ],
  );
});

test("no project leaves every folder empty", () => {
  const sources = modelSources(["opencode"], [], null);

  assert.equal(sources[0]?.folder, null);
});
