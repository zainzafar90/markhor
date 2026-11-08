import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentModels, ModelInfo } from "../contract/agent/model-list-contract.ts";
import { changeFailure, sendModel, shownModel } from "./model-change.ts";
import {
  chipLabel,
  runModelName,
  idAddsInfo,
  imageInput,
  listNote,
  modelChoices,
  modelIdProblem,
  modelLabel,
  type ModelList,
} from "./model-choices.ts";

function model(id: string, label: string, isDefault = false): ModelInfo {
  return {
    id,
    label,
    is_default: isDefault,
    efforts: null,
    context_window: null,
    accepts_images: null,
  };
}

function listed(models: ModelInfo[] | null, problem: string | null = null): ModelList {
  const agent: AgentModels = {
    harness: "codex",
    source: models === null ? null : "agent",
    fetched_at: null,
    models,
    problem,
  };

  return { kind: "listed", agent };
}

test("default always leads and names the agent's own pick", () => {
  const list = listed([model("gpt-5.5", "GPT-5.5"), model("gpt-5.5-codex", "Codex", true)]);
  const choices = modelChoices(list, "default");

  assert.deepEqual(
    choices.map((choice) => choice.id),
    ["default", "gpt-5.5", "gpt-5.5-codex"],
  );
  assert.equal(choices[0]?.label, "Default (Codex)");
  assert.equal(choices[1]?.hint, null, "a label equal to its id adds no hint");
  assert.equal(choices[2]?.hint, "gpt-5.5-codex");
});

test("a listed default alias is not shown twice", () => {
  const choices = modelChoices(listed([model("default", "Default (Opus)", true)]), "default");

  assert.deepEqual(choices, [{ id: "default", label: "Default (Opus)", hint: null }]);
});

test("a custom model stays pickable when the list does not know it", () => {
  const choices = modelChoices(listed([model("opus", "Opus")]), "claude-opus-5-5");

  assert.deepEqual(choices.at(-1), {
    id: "claude-opus-5-5",
    label: "claude-opus-5-5",
    hint: "custom",
  });
  assert.equal(modelLabel(choices, "claude-opus-5-5"), "claude-opus-5-5");
  assert.equal(modelLabel(choices, "opus"), "Opus");
});

test("an unknown or failed list still offers default and the chat's model", () => {
  for (const list of [
    { kind: "loading" } as const,
    { kind: "failed", message: "offline" } as const,
    listed(null, "no OpenCode server is running"),
  ]) {
    assert.deepEqual(
      modelChoices(list, "anthropic/sonnet").map((choice) => choice.id),
      ["default", "anthropic/sonnet"],
    );
  }
});

test("the note says why a list is short, and nothing when complete", () => {
  assert.equal(listNote({ kind: "loading" }), "Loading models…");
  assert.equal(listNote({ kind: "failed", message: "offline" }), "Models unavailable: offline");
  assert.equal(listNote(listed(null, "no server")), "no server");
  assert.equal(listNote(listed([model("opus", "Opus")])), null);
});

test("custom ids follow the server's argv-safe rule on the raw value", () => {
  assert.equal(modelIdProblem("opus[1m]"), null);
  assert.match(modelIdProblem(" opus[1m] ") ?? "", /Use only/, "spaces are not trimmed here");
  assert.equal(modelIdProblem("openrouter/anthropic/claude-sonnet:beta@2"), null);
  assert.equal(modelIdProblem(""), "Type a model id.");
  assert.match(modelIdProblem("a\u0000b") ?? "", /Use only/);
  assert.equal(modelIdProblem("--dangerously-skip"), "A model id can't start with -.");
  assert.match(modelIdProblem("a b") ?? "", /Use only/);
  assert.match(modelIdProblem("x;rm -rf") ?? "", /Use only/);
  assert.match(modelIdProblem("m".repeat(129)) ?? "", /at most 128/);
  assert.equal(modelIdProblem("m".repeat(128)), null);
});

test("every send carries the shown model once the saved one is known", () => {
  const saving = { kind: "saving", model: "opus" } as const;
  const failed = { kind: "failed", message: "no" } as const;

  assert.equal(shownModel("default", saving), "opus");
  assert.equal(sendModel("default", saving), "opus");
  assert.equal(shownModel("default", failed), "default", "a failed pick reverts");
  assert.equal(sendModel("default", failed), "default");
  assert.equal(sendModel("sonnet", { kind: "idle" }), "sonnet");
  assert.equal(sendModel(null, { kind: "idle" }), null, "not loaded: the server decides");
});

const NO_REPLY = "No reply from this server. It may have gone through; check before trying again.";

test("an unknown outcome says the change may have landed", () => {
  const unknown = changeFailure({ kind: "unknown", reason: "timeout" });
  const rejected = changeFailure({
    kind: "rejected",
    status: 400,
    error: { environment_id: null, error: "invalid", message: "bad model" },
    retryAfterMs: null,
  });

  assert.deepEqual(unknown, {
    kind: "failed",
    message: `Model may not have changed. ${NO_REPLY}`,
  });
  assert.deepEqual(rejected, {
    kind: "failed",
    message: "Model not changed: That wasn't accepted: bad model.",
  });
});

test("the chip names the model Default runs, else what it last ran", () => {
  const named = listed([model("default", "Default", false), model("opus", "Opus 5.5", true)]);
  const bare = listed([model("default", "Default", false)]);

  assert.equal(chipLabel(named, modelChoices(named, "default"), "default"), "Opus 5.5");
  assert.equal(chipLabel(bare, modelChoices(bare, "default"), "default"), "Default");
  assert.equal(
    chipLabel(bare, modelChoices(bare, "default"), "default", "claude-opus-5-5"),
    "Opus 5.5",
  );
  assert.equal(chipLabel(named, modelChoices(named, "opus"), "opus"), "Opus 5.5");
});

test("a run's model id reads as a name", () => {
  assert.equal(runModelName("claude-opus-5-5"), "Opus 5.5");
  assert.equal(runModelName("claude-sonnet-4-5-20250929"), "Sonnet 4.5");
  assert.equal(runModelName("claude-fable-5-1"), "Fable 5.1");
});

test("an id shows only when the label does not already spell it", () => {
  assert.equal(idAddsInfo("Opus 5.5", "opus"), false);
  assert.equal(idAddsInfo("Opus, 1M context", "opus[1m]"), false);
  assert.equal(idAddsInfo("Opus 4.1", "claude-opus-4-1-20250805"), true);
});

test("image input follows the selected model, or the agent's pick on default", () => {
  const list = listed([
    { ...model("a", "A"), accepts_images: true },
    { ...model("b", "B", true), accepts_images: false },
    model("c", "C"),
  ]);

  assert.equal(imageInput(list, "a"), true);
  assert.equal(imageInput(list, "b"), false);
  assert.equal(imageInput(list, "c"), null);
  assert.equal(imageInput(list, "default"), false);
  assert.equal(imageInput(list, "custom"), null);
  assert.equal(imageInput({ kind: "loading" }, "a"), null);
});
