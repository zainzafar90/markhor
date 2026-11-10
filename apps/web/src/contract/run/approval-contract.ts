import { readExact, readOptionalStr, readUuid } from "../contract-reader.ts";
import { readOptionalFlag } from "../workspace/attachment-contract.ts";

export const APPROVAL_STATUSES = [
  "pending",
  "allowed",
  "allowed_session",
  "denied",
  "expired",
] as const;

export type ApprovalStatus = (typeof APPROVAL_STATUSES)[number];

const RESOLVED_APPROVAL_STATUSES = ["allowed", "allowed_session", "denied", "expired"] as const;

export type ResolvedApprovalStatus = (typeof RESOLVED_APPROVAL_STATUSES)[number];

export const DECISIONS = ["allow", "allow_session", "deny"] as const;

export type Decision = (typeof DECISIONS)[number];

export type ApprovalDecision = { decision: Decision };

export type ApprovalReply = {
  environment_id: string;
  approval_id: string;
  status: ResolvedApprovalStatus;
};

export type ApprovalRequested = {
  approval_id: string;
  tool_name: string;
  summary: string;
  can_allow_session: boolean;
  /* sub-agent label; Claude only */
  origin?: string;
};

export type ApprovalResolved = { approval_id: string; status: ResolvedApprovalStatus };

export function approvalBlockId(approvalId: string): string {
  return `apr:${approvalId}`;
}

export function decidedStatus(decision: Decision): ResolvedApprovalStatus {
  if (decision === "allow_session") {
    return "allowed_session";
  }

  return decision === "allow" ? "allowed" : "denied";
}

export function readApprovalDecision(value: unknown): ApprovalDecision {
  return { decision: readExact(value, "decision", ["decision"]).oneOf("decision", DECISIONS) };
}

export function readApprovalReply(value: unknown): ApprovalReply {
  const reply = readExact(value, "approval", ["environment_id", "approval_id", "status"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    approval_id: readUuid(reply, "approval_id"),
    status: reply.oneOf("status", RESOLVED_APPROVAL_STATUSES),
  };
}

export function readApprovalRequested(value: unknown, path: string): ApprovalRequested {
  const data = readExact(
    value,
    path,
    ["approval_id", "tool_name", "summary"],
    ["can_allow_session", "origin"],
  );
  const origin = readOptionalStr(data, "origin");

  return {
    approval_id: readUuid(data, "approval_id"),
    tool_name: data.str("tool_name"),
    summary: data.str("summary"),
    can_allow_session: readOptionalFlag(data, "can_allow_session"),
    ...(origin === null ? {} : { origin }),
  };
}

export function readApprovalResolved(value: unknown, path: string): ApprovalResolved {
  const data = readExact(value, path, ["approval_id", "status"]);

  return {
    approval_id: readUuid(data, "approval_id"),
    status: data.oneOf("status", RESOLVED_APPROVAL_STATUSES),
  };
}
