import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { ApprovalDecision } from "../contract/run/approval-contract.ts";
import type { SubmitCommand } from "../contract/run/command-contract.ts";
import type {
  AgentOptionsChange,
  ChatSettings,
} from "../contract/conversation/chat-settings-contract.ts";
import type { CreateConversation } from "../contract/conversation/conversation-contract.ts";
import type { RenameConversation } from "../contract/conversation/conversation-rename-contract.ts";
import type { MarkChange } from "../contract/conversation/conversation-marks-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { QuestionAnswerBody } from "../contract/run/question-contract.ts";
import type { OkReply, ResolveCommand } from "../contract/conversation/reply-contract.ts";
import { PAGE_LIMIT } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import { decideMockApproval } from "./mock-approval.ts";
import { answerMockQuestion } from "./mock-question.ts";
import { submitMockCommand } from "./mock-command-submit.ts";
import { createMockConversation } from "./mock-conversation-create.ts";
import { writeMockHandoff } from "./mock-handoff-divider.ts";
import { createJournal, emit, type MockConversation } from "./mock-journal.ts";
import { readPage } from "./mock-page.ts";
import { markMockConversation } from "./mock-marks.ts";
import { ok, rejection } from "./mock-reply.ts";
import { RECOVERED_PAUSE_REASON } from "./mock-recovery.ts";
import { startMockRun } from "./mock-run.ts";
import { mockSteerHarnesses } from "./mock-steer.ts";
import { mockSendAgain } from "./mock-send-again.ts";
import { searchMock } from "./mock-search.ts";
import { summarize } from "./mock-summary.ts";
import { renameMockConversation } from "./mock-title.ts";
import { listMockModels } from "./mock-models.ts";
import { changeMockAgentOptions, changeMockSettings } from "./mock-settings.ts";

export type MockServer = ReturnType<typeof createMockServer>;

const PAUSE_REASONS = {
  failed: "run failed",
  interrupted: "run interrupted",
  unknown: "dispatch unknown",
  recovered: RECOVERED_PAUSE_REASON,
} as const;

export type MockServerOptions = {
  stepDelayMs: number;
  harnesses?: readonly Harness[];
  acpAgents?: readonly AcpAgent[];
  home?: string;
};

export function createMockServer(options: MockServerOptions) {
  const journal = createJournal(options.harnesses ?? ["claude"], options.home);

  function drain(conversation: MockConversation): void {
    if (conversation.activeRun || conversation.pausedReason !== null) {
      return;
    }

    const command = journal.commands.get(conversation.queue.shift() ?? "");

    if (!command) {
      return;
    }

    writeMockHandoff(journal, conversation, command);
    startMockRun(journal, conversation, command, options.stepDelayMs, (end) => {
      if (end === "completed") {
        drain(conversation);
        return;
      }

      conversation.pausedReason = PAUSE_REASONS[end];
      conversation.pausedBy = command.receipt.command_id;
      emit(
        journal,
        conversation,
        { runId: null, commandId: null },
        { type: "queue.paused", data: { reason: conversation.pausedReason } },
      );
    });
  }

  function resume(conversation: MockConversation, reason: string): void {
    if (conversation.pausedReason === null) {
      return;
    }

    conversation.pausedReason = null;
    conversation.pausedBy = null;
    emit(
      journal,
      conversation,
      { runId: null, commandId: null },
      { type: "queue.resumed", data: { reason } },
    );
    drain(conversation);
  }

  function resolveCommand(commandId: string, body: ResolveCommand): ApiResult<OkReply> {
    const command = journal.commands.get(commandId);
    const conversation = journal.conversations.get(command?.receipt.conversation_id ?? "");

    if (!command || !conversation) {
      return rejection(journal, "not_found", "unknown command");
    }

    const allowed =
      command.status === "dispatch_unknown" ||
      (body.action === "cancel" && command.status === "queued");

    if (!allowed) {
      return rejection(journal, "invalid", `cannot ${body.action} a ${command.status} command`);
    }

    const wasUnknown = command.status === "dispatch_unknown";

    command.status = body.action === "cancel" ? "cancelled" : "completed";
    conversation.queue = conversation.queue.filter((id) => id !== commandId);
    emit(
      journal,
      conversation,
      { runId: command.runId, commandId },
      { type: "command.resolved", data: body },
    );

    if (wasUnknown) {
      resume(conversation, "dispatch_unknown resolved");
    }

    return ok(200, { environment_id: journal.environmentId });
  }

  return {
    journal,
    drain,
    createConversation: (body: CreateConversation) => createMockConversation(journal, body),
    renameConversation: (conversationId: string, body: RenameConversation) =>
      renameMockConversation(journal, conversationId, body),
    changeSettings: (conversationId: string, body: ChatSettings) =>
      changeMockSettings(journal, conversationId, body),
    changeAgentOptions: (conversationId: string, body: AgentOptionsChange) =>
      changeMockAgentOptions(journal, conversationId, body),
    markConversation: (conversationId: string, change: MarkChange) =>
      markMockConversation(journal, conversationId, change),
    listModels: (harness: Harness) => listMockModels(journal, harness),
    submitCommand: (conversationId: string, body: SubmitCommand) =>
      submitMockCommand(journal, conversationId, body, drain),
    resolveCommand,
    sendAgain: (commandId: string) =>
      mockSendAgain(journal, commandId, {
        cancel: (id) => resolveCommand(id, { action: "cancel" }),
        submit: (conversationId, body) => submitMockCommand(journal, conversationId, body, drain),
      }),
    decideApproval: (approvalId: string, body: ApprovalDecision) =>
      decideMockApproval(journal, approvalId, body),
    answerQuestion: (questionId: string, body: QuestionAnswerBody) =>
      answerMockQuestion(journal, questionId, body),
    environment: () => ({
      environment_id: journal.environmentId,
      journal_generation: journal.generation,
      seq: journal.seq,
      harnesses: [...journal.harnesses],
      steer_harnesses: mockSteerHarnesses(journal.harnesses),
      acp_agents: [...(options.acpAgents ?? [])],
      machine_name: "Zains-MacBook-Pro",
    }),
    search: (q: string, conversationId: string | null, limit: number | null) =>
      searchMock(journal, q, conversationId, limit),
    listConversations: () => ({
      environment_id: journal.environmentId,
      conversations: summarize(journal),
    }),
    resumeQueue(conversationId: string): ApiResult<OkReply> {
      const conversation = journal.conversations.get(conversationId);

      if (!conversation) {
        return rejection(journal, "not_found", "unknown conversation");
      }

      resume(conversation, "user resumed");
      return ok(200, { environment_id: journal.environmentId });
    },
    getBlocks(conversationId: string, before: number | null) {
      const conversation = journal.conversations.get(conversationId);

      return conversation
        ? ok(200, readPage(journal, conversation, before, PAGE_LIMIT))
        : rejection(journal, "not_found", "unknown conversation");
    },
    getBlob(blobId: string): ApiResult<string> {
      const blob = journal.blobs.get(blobId);

      return blob === undefined ? rejection(journal, "not_found", "unknown blob") : ok(200, blob);
    },
  };
}
