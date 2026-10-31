import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import type {
  PrLineComment,
  PrVerdict,
  PrWrite,
} from "../../contract/git/pull-request-write-contract.ts";

export const VERDICT_LABELS: Record<PrVerdict, string> = {
  comment: "Comment",
  approve: "Approve",
  request_changes: "Request changes",
};

export function verdictOf(draft: PrDraftBody): PrVerdict {
  return draft.verdict ?? "comment";
}

/* an approval needs nothing; the others need something to say */
export function gateReason(verdict: PrVerdict, summary: string, comments: number): string | null {
  if (verdict === "approve" || summary.trim() !== "" || comments > 0) {
    return null;
  }

  return "Add a summary or a line comment first.";
}

export function placeOf(comment: PrLineComment): string {
  return comment.start_line === null
    ? `${comment.path}:${comment.line}`
    : `${comment.path}:${comment.start_line}-${comment.line}`;
}

/* null: the review still matches the head it was read against */
export function movedComments(draft: PrDraftBody, shownHead: string): string[] | null {
  if (draft.line_comments.length === 0 || draft.head === null || draft.head === shownHead) {
    return null;
  }

  return draft.line_comments.map(placeOf);
}

export type ReviewWrite = Extract<PrWrite, { kind: "review" }>;

export function reviewWrite(draft: PrDraftBody): ReviewWrite {
  const summary = draft.text.trim();

  return {
    kind: "review",
    verdict: verdictOf(draft),
    summary: summary === "" ? null : summary,
    comments: draft.line_comments,
  };
}
