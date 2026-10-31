import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";

/* the server refuses more */
export const MAX_REVIEW_COMMENTS = 50;
export const FULL_REVIEW = "A review holds 50 comments. Submit this one first.";

export type ReviewAdd = { kind: "added"; draft: PrDraftBody } | { kind: "full"; message: string };

function same(a: PrLineComment, b: PrLineComment): boolean {
  return (
    a.path === b.path &&
    a.line === b.line &&
    a.start_line === b.start_line &&
    a.side === b.side &&
    a.body === b.body
  );
}

/* the first comment fixes the head; later ones keep it */
export function addLineComment(
  draft: PrDraftBody,
  comment: PrLineComment,
  shownHead: string,
): ReviewAdd {
  if (draft.line_comments.some((each) => same(each, comment))) {
    return { kind: "added", draft };
  }

  if (draft.line_comments.length >= MAX_REVIEW_COMMENTS) {
    return { kind: "full", message: FULL_REVIEW };
  }

  const head = draft.line_comments.length === 0 ? shownHead : (draft.head ?? shownHead);

  return {
    kind: "added",
    draft: { ...draft, head, line_comments: [...draft.line_comments, comment] },
  };
}

export function removeLineComment(draft: PrDraftBody, index: number): PrDraftBody {
  const line_comments = draft.line_comments.filter((_, at) => at !== index);

  return { ...draft, head: line_comments.length === 0 ? null : draft.head, line_comments };
}
