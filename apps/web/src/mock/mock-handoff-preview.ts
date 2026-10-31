import type { ApiResult } from "../api/markhor-api.ts";
import type { HandoffPreview } from "../contract/transfer/handoff-preview-contract.ts";
import { agentName } from "../handoff/handoff-agent-label.ts";
import { runKey } from "./mock-handoff-account.ts";
import { MOCK_BUDGET_TOKENS, mockBrief, type MockBrief } from "./mock-handoff-brief.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

export function mockBriefFor(chat: MockConversation): MockBrief {
  const pending = chat.pendingSwitch;

  if (!pending) {
    return { kind: "none" };
  }

  const seen = pending.resumes ? (chat.agentRuns?.[runKey(chat)] ?? null) : null;

  return mockBrief(chat, agentName(pending.from, []), seen);
}

export function previewMockHandoff(
  journal: MockJournal,
  chatId: string,
): ApiResult<HandoffPreview> {
  const chat = journal.conversations.get(chatId);

  if (!chat) {
    return rejection(journal, "not_found", "conversation not found");
  }

  const brief = mockBriefFor(chat);

  return ok(200, {
    environment_id: journal.environmentId,
    pending: chat.pendingSwitch ?? null,
    brief:
      brief.kind === "brief"
        ? {
            text: brief.text,
            tokens: brief.tokens,
            budget_tokens: MOCK_BUDGET_TOKENS,
            omitted_turns: brief.omitted,
          }
        : null,
    refusal: brief.kind === "refused" ? brief.message : null,
  });
}
