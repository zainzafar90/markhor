import assert from "node:assert/strict";
import { test } from "node:test";

import type { ModelInfo } from "../contract/agent/model-list-contract.ts";
import type { ModelList } from "../models/model-choices.ts";
import { AGENT_SUPPORT } from "./agent-controls.ts";
import { effortChoices, effortOptions } from "./effort-choices.ts";

test("cursor runs full access only, with plan mode and no effort levels", () => {
  assert.deepEqual(AGENT_SUPPORT.cursor.modes, ["full_access"]);
  assert.equal(AGENT_SUPPORT.cursor.plan, true);
  assert.deepEqual(effortChoices({ kind: "loading" }, "cursor", "default"), { kind: "loading" });
});

function listed(models: ModelInfo[]): ModelList {
  return {
    kind: "listed",
    agent: { harness: "codex", source: "agent", fetched_at: null, models, problem: null },
  };
}

const codex = listed([
  {
    id: "gpt-5.5-codex",
    label: "GPT-5.5 Codex",
    is_default: true,
    efforts: ["low", "high"],
    context_window: null,
    accepts_images: null,
  },
  {
    id: "gpt-mini",
    label: "Mini",
    is_default: false,
    efforts: null,
    context_window: null,
    accepts_images: null,
  },
]);

test("the default model's efforts apply when the chat uses Default", () => {
  assert.deepEqual(effortChoices(codex, "codex", "default"), {
    kind: "listed",
    efforts: ["low", "high"],
  });
});

test("a model without effort levels offers none", () => {
  assert.deepEqual(effortChoices(codex, "codex", "gpt-mini"), { kind: "none" });
});

test("pi's thinking levels show without a model list", () => {
  const choices = effortChoices({ kind: "loading" }, "pi", "default");

  assert.equal(choices.kind, "listed");
  assert.ok(choices.kind === "listed" && choices.efforts.includes("minimal"));
});

test("a saved effort the model no longer lists stays visible", () => {
  const choices = effortChoices(codex, "codex", "default");

  assert.deepEqual(effortOptions(choices, "max"), ["default", "low", "high", "max"]);
  assert.deepEqual(effortOptions({ kind: "none" }, "default"), ["default"]);
});
