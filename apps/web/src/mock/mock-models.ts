import type { ApiResult } from "../api/api-result.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentModels, ModelInfo, ModelsReply } from "../contract/agent/model-list-contract.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

const EFFORTS = ["low", "medium", "high", "xhigh", "max"];

function model(id: string, label: string, isDefault = false): ModelInfo {
  return {
    id,
    label,
    is_default: isDefault,
    efforts: EFFORTS,
    context_window: null,
    accepts_images: null,
  };
}

/* mirrors the adapters' shapes, not live lists */
const LISTED: Partial<Record<Harness, ModelInfo[]>> = {
  claude: [
    model("default", "Default", true),
    model("fable", "Fable"),
    model("opus", "Opus 5.5"),
    model("sonnet", "Sonnet"),
    model("haiku", "Haiku"),
    model("opus[1m]", "Opus, 1M context"),
  ],
  codex: [model("gpt-5.5-codex", "GPT-5.5 Codex", true), model("gpt-5.5", "GPT-5.5")],
};

/* what the agent itself runs for Default */
export function mockRunModel(harness: Harness, snapshot: string): string {
  return snapshot === DEFAULT_MODEL ? mockAgentDefault(harness) : snapshot;
}

export function mockAgentDefault(harness: Harness): string {
  const own = LISTED[harness]?.find((each) => each.is_default && each.id !== DEFAULT_MODEL);

  return own?.id ?? `${harness}-default`;
}

function agentModels(harness: Harness): AgentModels {
  const models = LISTED[harness] ?? null;

  return {
    harness,
    source: models === null ? null : "static",
    fetched_at: null,
    models,
    problem: models === null ? `no ${harness} model list in the mock` : null,
  };
}

export function listMockModels(journal: MockJournal, harness: Harness): ApiResult<ModelsReply> {
  if (!journal.harnesses.includes(harness)) {
    return rejection(journal, "unsupported", `harness ${harness} is not enabled on this server`);
  }

  return ok(200, { environment_id: journal.environmentId, agents: [agentModels(harness)] });
}
