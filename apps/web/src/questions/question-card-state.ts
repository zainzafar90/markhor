import type {
  AnswerItem,
  QuestionAction,
  QuestionStatus,
  ResolvedQuestionStatus,
} from "../contract/run/question-contract.ts";

export type LocalAnswer =
  | { kind: "idle" }
  | { kind: "sending"; action: QuestionAction }
  | { kind: "answered"; status: ResolvedQuestionStatus; answers: AnswerItem[] }
  | { kind: "checking" }
  | { kind: "failed"; message: string };

export type QuestionCardView =
  | { kind: "pending"; sending: QuestionAction | null; error: string | null }
  | { kind: "checking" }
  | { kind: "resolved"; status: ResolvedQuestionStatus; label: string; answers: AnswerItem[] };

const RESOLVED_LABEL: Record<ResolvedQuestionStatus, string> = {
  answered: "Answered",
  skipped: "Skipped",
  expired: "Expired (run ended)",
};

function resolved(status: ResolvedQuestionStatus, answers: AnswerItem[]): QuestionCardView {
  return { kind: "resolved", status, label: RESOLVED_LABEL[status], answers };
}

/* the server's block status always wins */
export function questionCardView(
  block: { status: QuestionStatus; answers: AnswerItem[] },
  local: LocalAnswer,
): QuestionCardView {
  if (block.status !== "pending") {
    return resolved(block.status, block.answers);
  }

  switch (local.kind) {
    case "answered": {
      return resolved(local.status, local.answers);
    }
    case "checking": {
      return { kind: "checking" };
    }
    case "sending": {
      return { kind: "pending", sending: local.action, error: null };
    }
    case "failed": {
      return { kind: "pending", sending: null, error: local.message };
    }
    case "idle": {
      return { kind: "pending", sending: null, error: null };
    }
  }
}
