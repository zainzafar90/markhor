import {
  decidedStatus,
  type ApprovalDecision,
  type ApprovalReply,
  type Decision,
} from "../contract/run/approval-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type RunIds = { runId: string; commandId: string };

const PLAN_FLAG = "/plan-approve";

function requestFor(text: string): { tool_name: string; summary: string } {
  return text.includes(PLAN_FLAG)
    ? { tool_name: "ExitPlanMode", summary: "Plan ready" }
    : { tool_name: "Bash", summary: "touch demo.txt" };
}

export function requestMockApproval(
  journal: MockJournal,
  conversation: MockConversation,
  ids: RunIds,
  onDecided: (decision: Decision) => void,
  text = "",
): void {
  const id = uuidV7();

  journal.approvals.set(id, {
    id,
    conversationId: conversation.id,
    ...ids,
    status: "pending",
    onDecided,
  });
  emit(journal, conversation, ids, {
    type: "run.approval_requested",
    data: {
      approval_id: id,
      ...requestFor(text),
      can_allow_session: true,
    },
  });
}

/* a run that ends leaves nothing answerable */
export function expireMockApprovals(
  journal: MockJournal,
  conversation: MockConversation,
  ids: RunIds,
): void {
  for (const approval of journal.approvals.values()) {
    if (approval.runId === ids.runId && approval.status === "pending") {
      approval.status = "expired";
      emit(journal, conversation, ids, {
        type: "run.approval_resolved",
        data: { approval_id: approval.id, status: "expired" },
      });
    }
  }
}

export function hasPendingMockApproval(journal: MockJournal, conversationId: string): boolean {
  return [...journal.approvals.values()].some(
    (approval) => approval.conversationId === conversationId && approval.status === "pending",
  );
}

/* first answer wins; the same answer replays */
export function decideMockApproval(
  journal: MockJournal,
  approvalId: string,
  body: ApprovalDecision,
): ApiResult<ApprovalReply> {
  const approval = journal.approvals.get(approvalId);
  const conversation = journal.conversations.get(approval?.conversationId ?? "");

  if (!approval || !conversation) {
    return rejection(journal, "not_found", "unknown approval");
  }

  const wanted = decidedStatus(body.decision);
  const reply = { environment_id: journal.environmentId, approval_id: approvalId, status: wanted };

  if (approval.status === wanted) {
    return ok(200, reply);
  }

  if (approval.status !== "pending") {
    return rejection(journal, "approval_resolved", `approval was already ${approval.status}`);
  }

  approval.status = wanted;
  emit(journal, conversation, approval, {
    type: "run.approval_resolved",
    data: { approval_id: approvalId, status: wanted },
  });
  approval.onDecided(body.decision);

  return ok(200, reply);
}
