import { carriedComments } from "../reply-comments/reply-comment-carried.ts";
import { foldComments, type ReplyComment } from "../reply-comments/reply-comment-format.ts";

type StoredCleanup = { clearDraft: boolean; commentIds: string[] };

/* comments leave one by one; the draft only when unchanged */
export function cleanupAfterStored(
  draft: string,
  unchanged: boolean,
  tray: readonly ReplyComment[],
  stored: string,
): StoredCleanup {
  const carried = carriedComments(tray, stored);

  return {
    clearDraft: unchanged && foldComments(draft, carried) === stored,
    commentIds: carried.map((comment) => comment.id),
  };
}
