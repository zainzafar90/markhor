import type { ApiResult } from "../api/api-result.ts";
import type {
  AgentOptionsChange,
  ChatSettings,
  ChatSettingsReply,
} from "../contract/conversation/chat-settings-contract.ts";
import { AGENT_SUPPORT, nativeControls } from "../controls/agent-controls.ts";
import { modelIdProblem } from "../models/model-choices.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Values = Pick<
  ChatSettingsReply,
  "subagents" | "default_model" | "permission_mode" | "plan" | "effort"
>;

const FIELDS = ["subagents", "default_model", "permission_mode", "plan", "effort"] as const;

/* as the server: the last settings event's seq */
export function mockSettingsRevision(journal: MockJournal, conversationId: string): number {
  const last = journal.events.findLast(
    (event) =>
      event.conversation_id === conversationId && event.type === "conversation.settings_changed",
  );

  return last?.seq ?? 0;
}

function current(conversation: MockConversation): Values {
  return {
    subagents: conversation.subagents,
    default_model: conversation.defaultModel,
    ...conversation.controls,
  };
}

/* as the server: values at that revision */
function valuesAt(journal: MockJournal, conversation: MockConversation, revision: number) {
  for (const event of journal.events) {
    if (event.conversation_id !== conversation.id) {
      continue;
    }

    if (revision === 0 && event.type === "conversation.created") {
      const { subagents, default_model } = event.data;

      return { subagents, default_model, ...nativeControls(conversation.harness) };
    }

    if (event.seq === revision && event.type === "conversation.settings_changed") {
      return event.data;
    }
  }

  return null;
}

function problemOf(body: ChatSettings, conversation: MockConversation): string | null {
  const support = AGENT_SUPPORT[conversation.harness];

  if (FIELDS.every((field) => body[field] === null)) {
    return "nothing to change";
  }

  if (body.permission_mode !== null && !support.modes.includes(body.permission_mode)) {
    return `${conversation.harness} has no ${body.permission_mode} mode`;
  }

  if (body.plan === "on" && !support.plan) {
    return `${conversation.harness} has no plan mode`;
  }

  return body.default_model === null ? null : modelIdProblem(body.default_model);
}

export function changeMockSettings(
  journal: MockJournal,
  conversationId: string,
  body: ChatSettings,
): ApiResult<ChatSettingsReply> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "conversation not found");
  }

  const problem = problemOf(body, conversation);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const now = current(conversation);
  const next: Values = {
    subagents: body.subagents ?? now.subagents,
    default_model: body.default_model ?? now.default_model,
    permission_mode: body.permission_mode ?? now.permission_mode,
    plan: body.plan ?? now.plan,
    effort: body.effort ?? now.effort,
  };
  const replayed = FIELDS.every((field) => next[field] === now[field]);
  const revision = mockSettingsRevision(journal, conversationId);
  const expected = body.expected_settings_revision;
  const then = expected === null ? now : valuesAt(journal, conversation, expected);
  const conflict =
    then === null ||
    FIELDS.some((field) => next[field] !== now[field] && then[field] !== now[field]);

  if (!replayed && expected !== null && expected !== revision && conflict) {
    const message = `settings changed since revision ${expected}; now at ${revision}`;

    return rejection(journal, "settings_conflict", message);
  }

  if (!replayed) {
    const { subagents, default_model, ...controls } = next;

    conversation.subagents = subagents;
    conversation.defaultModel = default_model;
    conversation.controls = controls;
    emit(
      journal,
      conversation,
      { runId: null, commandId: null },
      { type: "conversation.settings_changed", data: next },
    );
  }

  const started = [...journal.commands.values()].some(
    (command) => command.receipt.conversation_id === conversationId,
  );

  return ok(200, {
    environment_id: journal.environmentId,
    replayed,
    conversation_id: conversationId,
    ...next,
    settings_revision: mockSettingsRevision(journal, conversationId),
    uncached_reread: !replayed && started,
  });
}

/* no revision check: the mock has one writer */
export function changeMockAgentOptions(
  journal: MockJournal,
  conversationId: string,
  body: AgentOptionsChange,
): ApiResult<ChatSettingsReply> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "conversation not found");
  }

  if (body.fast_mode === null && body.thinking === null) {
    return rejection(journal, "invalid", "agent options body changes nothing");
  }

  const before = conversation.controls.agent_options ?? {};
  const agent_options = {
    ...before,
    ...(body.fast_mode === null ? {} : { fast_mode: body.fast_mode }),
    ...(body.thinking === null ? {} : { thinking: body.thinking }),
  };
  const next = { ...current(conversation), agent_options };

  conversation.controls = { ...conversation.controls, agent_options };
  emit(
    journal,
    conversation,
    { runId: null, commandId: null },
    { type: "conversation.settings_changed", data: next },
  );

  return ok(200, {
    environment_id: journal.environmentId,
    replayed: false,
    conversation_id: conversationId,
    ...next,
    settings_revision: mockSettingsRevision(journal, conversationId),
    uncached_reread: false,
  });
}
