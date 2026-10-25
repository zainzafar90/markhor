import type { ApiResult } from "../api/zenro-api.ts";
import type { ChatSettings, ChatSettingsReply } from "../contract/chat-settings-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { AgentModels, ModelInfo, ModelsReply } from "../contract/model-list-contract.ts";
import { DEFAULT_MODEL, modelIdProblem } from "../models/model-choices.ts";
import { emit, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

const EFFORTS = ["low", "medium", "high", "xhigh", "max"];

function model(id: string, label: string, isDefault = false): ModelInfo {
  return { id, label, is_default: isDefault, efforts: EFFORTS };
}

/* mirrors the adapters' shapes, not live lists */
const LISTED: Partial<Record<Harness, ModelInfo[]>> = {
  claude: [
    model("default", "Default", true),
    model("fable", "Fable"),
    model("opus", "Opus"),
    model("sonnet", "Sonnet"),
    model("haiku", "Haiku"),
    model("opus[1m]", "Opus, 1M context"),
  ],
  codex: [model("gpt-5.5-codex", "GPT-5.5 Codex", true), model("gpt-5.5", "GPT-5.5")],
};

/* what the agent itself runs for Default */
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

/* as the server: the last settings event's seq */
export function mockSettingsRevision(journal: MockJournal, conversationId: string): number {
  const last = journal.events.findLast(
    (event) =>
      event.conversation_id === conversationId && event.type === "conversation.settings_changed",
  );

  return last?.seq ?? 0;
}

export function changeMockSettings(
  journal: MockJournal,
  conversationId: string,
  body: ChatSettings,
): ApiResult<ChatSettingsReply> {
  const conversation = journal.conversations.get(conversationId);
  const problem = body.default_model === null ? null : modelIdProblem(body.default_model);

  if (problem !== null || (body.default_model === null && body.subagents === null)) {
    return rejection(journal, "invalid", problem ?? "nothing to change");
  }

  if (!conversation) {
    return rejection(journal, "not_found", "conversation not found");
  }

  const subagents = body.subagents ?? conversation.subagents;
  const defaultModel = body.default_model ?? conversation.defaultModel;
  const replayed =
    subagents === conversation.subagents && defaultModel === conversation.defaultModel;
  const started = [...journal.commands.values()].some(
    (command) => command.receipt.conversation_id === conversationId,
  );
  const revision = mockSettingsRevision(journal, conversationId);
  const expected = body.expected_settings_revision;

  if (!replayed && expected !== null && expected !== revision) {
    const message = `settings changed since revision ${expected}; now at ${revision}`;

    return rejection(journal, "settings_conflict", message);
  }

  if (!replayed) {
    conversation.subagents = subagents;
    conversation.defaultModel = defaultModel;
    emit(
      journal,
      conversation,
      { runId: null, commandId: null },
      {
        type: "conversation.settings_changed",
        data: { subagents, default_model: defaultModel },
      },
    );
  }

  return ok(200, {
    environment_id: journal.environmentId,
    replayed,
    conversation_id: conversationId,
    subagents,
    default_model: defaultModel,
    settings_revision: mockSettingsRevision(journal, conversationId),
    uncached_reread: !replayed && started,
  });
}
