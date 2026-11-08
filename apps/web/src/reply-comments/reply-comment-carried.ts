import { isSame, type ReplyComment } from "./reply-comment-format.ts";
import { parseComments } from "./reply-comment-parse.ts";

/* tray comments the sent text already holds, matched one by one */
export function carriedComments(tray: readonly ReplyComment[], sent: string): ReplyComment[] {
  const open = [...(parseComments(sent)?.items ?? [])];

  return tray.filter((comment) => {
    const trimmed = { ...comment, comment: comment.comment.trim() };
    const at = open.findIndex((item) => isSame(item, trimmed));

    if (at < 0) {
      return false;
    }

    open.splice(at, 1);

    return true;
  });
}
