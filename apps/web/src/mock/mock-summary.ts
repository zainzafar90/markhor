import type {
  AttentionKind,
  ConversationStatus,
  ConversationSummary,
} from "../contract/conversation/conversation-contract.ts";
import { hasPendingMockApproval } from "./mock-approval.ts";
import { hasPendingMockQuestion } from "./mock-question.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { mockMarks, mockOutputSeqs } from "./mock-marks.ts";
import { mockSummaryBackground } from "./background/mock-background.ts";
import { mockSettingsRevision } from "./mock-settings.ts";
import { liveWorktreeOf } from "./workspace/mock-workspace-state.ts";

/* a pending approval or question outranks running */
function statusOf(journal: MockJournal, conversation: MockConversation): ConversationStatus {
  if (
    hasPendingMockApproval(journal, conversation.id) ||
    hasPendingMockQuestion(journal, conversation.id)
  ) {
    return "needs_attention";
  }

  if (conversation.activeRun || conversation.background?.awake) {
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

function attentionOf(
  journal: MockJournal,
  conversation: MockConversation,
  status: ConversationStatus,
): AttentionKind | null {
  if (status !== "needs_attention") {
    return null;
  }

  if (hasPendingMockQuestion(journal, conversation.id)) {
    return "question";
  }

  return hasPendingMockApproval(journal, conversation.id) ? "approval" : "recovery";
}

/* an active worktree with a pull request */
function openPrOf(journal: MockJournal, conversation: MockConversation): { open_pr?: true } {
  const worktree = liveWorktreeOf(journal.workspace, conversation.id);

  return worktree?.state === "active" && worktree.pr_number !== null ? { open_pr: true } : {};
}

function summaryOf(
  journal: MockJournal,
  conversation: MockConversation,
  outputs: ReadonlyMap<string, number>,
): ConversationSummary {
  const status = statusOf(journal, conversation);

  return {
    conversation_id: conversation.id,
    title: conversation.title,
    status,
    last_activity_at: conversation.lastActivityAt,
    queue_paused_reason: conversation.pausedReason,
    harness: conversation.harness,
    default_model: conversation.defaultModel,
    settings_revision: mockSettingsRevision(journal, conversation.id),
    ...conversation.controls,
    attention: attentionOf(journal, conversation, status),
    project_id: conversation.projectId,
    worktree_id: conversation.worktreeId,
    archived: conversation.archivedAt !== null,
    output_seq:
      outputs.get(conversation.id) ?? (SEEDED_OUTPUT.get(journal)?.has(conversation.id) ? 1 : 0),
    marks: mockMarks(journal, conversation.id),
    ...(conversation.startedBy === undefined ? {} : { started_by: conversation.startedBy }),
    ...(conversation.pendingSwitch === undefined
      ? {}
      : { pending_switch: conversation.pendingSwitch }),
    ...(conversation.account === undefined ? {} : { account_id: conversation.account }),
    ...(conversation.chatMove === undefined ? {} : { chat_move: conversation.chatMove }),
    ...mockSummaryBackground(conversation),
    ...openPrOf(journal, conversation),
    ...conversation.cache,
  };
}

/* seeded chats have no events */
const SEEDED_OUTPUT = new WeakMap<MockJournal, Set<string>>();

export function countSeededOutput(journal: MockJournal, conversationId: string): void {
  const known = SEEDED_OUTPUT.get(journal) ?? new Set<string>();

  known.add(conversationId);
  SEEDED_OUTPUT.set(journal, known);
}

export function summarize(journal: MockJournal, archived = false): ConversationSummary[] {
  const outputs = mockOutputSeqs(journal);

  return [...journal.conversations.values()]
    .filter((conversation) => (conversation.archivedAt !== null) === archived)
    .map((conversation) => summaryOf(journal, conversation, outputs))
    .toSorted((left, right) => right.last_activity_at.localeCompare(left.last_activity_at));
}
