import type { PrComment } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrWrite } from "../../contract/git/pull-request-write-contract.ts";

/* a cut body would overwrite the rest */
export function canEditComment(comment: PrComment): boolean {
  return comment.can_edit === true && !comment.body_cut;
}

export function editText(typed: string | null, comment: PrComment): string {
  return typed ?? comment.body;
}

export function commentEditWrite(comment: PrComment, text: string): PrWrite | null {
  const body = text.trim();

  if (!canEditComment(comment) || body === "" || body === comment.body.trim()) {
    return null;
  }

  return { kind: "edit_comment", comment_id: comment.id, body };
}

export function likeWrite(comment: PrComment): PrWrite {
  return { kind: "react", comment_id: comment.id, content: "thumbs_up" };
}

export function autoMergeWrite(enabled: boolean): PrWrite {
  return { kind: "auto_merge", enabled, method: null };
}
