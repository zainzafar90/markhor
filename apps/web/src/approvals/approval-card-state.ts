import type {
  ApprovalStatus,
  Decision,
  ResolvedApprovalStatus,
} from "../contract/run/approval-contract.ts";

export type LocalDecision =
  | { kind: "idle" }
  | { kind: "sending"; decision: Decision }
  | { kind: "decided"; status: ResolvedApprovalStatus }
  | { kind: "checking" }
  | { kind: "failed"; message: string };

export type ApprovalCardView =
  | { kind: "pending"; sending: Decision | null; error: string | null }
  | { kind: "checking" }
  | { kind: "resolved"; status: ResolvedApprovalStatus; label: string };

const RESOLVED_LABEL: Record<ResolvedApprovalStatus, string> = {
  allowed: "Allowed",
  allowed_session: "Allowed for session",
  denied: "Denied",
  expired: "Expired",
};

function resolved(status: ResolvedApprovalStatus): ApprovalCardView {
  return { kind: "resolved", status, label: RESOLVED_LABEL[status] };
}

/* the server's block status always wins */
export function approvalCardView(status: ApprovalStatus, local: LocalDecision): ApprovalCardView {
  if (status !== "pending") {
    return resolved(status);
  }

  switch (local.kind) {
    case "decided": {
      return resolved(local.status);
    }
    case "checking": {
      return { kind: "checking" };
    }
    case "sending": {
      return { kind: "pending", sending: local.decision, error: null };
    }
    case "failed": {
      return { kind: "pending", sending: null, error: local.message };
    }
    case "idle": {
      return { kind: "pending", sending: null, error: null };
    }
  }
}
