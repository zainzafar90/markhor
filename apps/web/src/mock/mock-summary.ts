import type { ConversationStatus, ConversationSummary } from "../contract/conversation-contract.ts";
import { hasPendingMockApproval } from "./mock-approval.ts";
import { hasPendingMockQuestion } from "./mock-question.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";

/* a pending approval or question outranks running */
function statusOf(journal: MockJournal, conversation: MockConversation): ConversationStatus {
  if (
    hasPendingMockApproval(journal, conversation.id) ||
    hasPendingMockQuestion(journal, conversation.id)
  ) {
    return "needs_attention";
  }

  if (conversation.activeRun) {
    return "running";
  }

  if (conversation.pausedReason !== null) {
    const needsAttention = [...journal.commands.values()].some(
      (command) =>
        command.receipt.conversation_id === conversation.id &&
        command.status === "dispatch_unknown",
    );

    return needsAttention ? "needs_attention" : "paused";
  }

  return conversation.queue.length > 0 ? "queued" : "idle";
}

export function summarize(journal: MockJournal): ConversationSummary[] {
  return [...journal.conversations.values()]
    .map((conversation) => ({
      conversation_id: conversation.id,
      title: conversation.title,
      status: statusOf(journal, conversation),
      last_activity_at: conversation.lastActivityAt,
      queue_paused_reason: conversation.pausedReason,
      harness: conversation.harness,
    }))
    .toSorted((left, right) => right.last_activity_at.localeCompare(left.last_activity_at));
}
