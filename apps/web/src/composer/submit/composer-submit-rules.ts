import { dropComments, replyTray } from "../../reply-comments/use-reply-comments.ts";
import { cleanupAfterStored } from "../../steer/stored/steer-stored.ts";
import type { ComposerText } from "../use-composer-text.ts";

export type SendBlockers = {
  hasContent: boolean;
  gateOpen: boolean;
  uploading: boolean;
  offline: boolean;
  chatGroupSending: boolean;
  declining: boolean;
  chatGroupBlocked: string | null;
  blocked: string | null;
};

export function canSendNow(each: SendBlockers): boolean {
  return (
    each.hasContent &&
    each.gateOpen &&
    (!each.uploading || each.offline) &&
    !each.chatGroupSending &&
    !each.declining &&
    each.chatGroupBlocked === null &&
    each.blocked === null
  );
}

export function clearAfterStored(
  draft: ComposerText,
  conversationId: string,
  startedRevision: number | null,
  stored: Parameters<typeof cleanupAfterStored>[3],
): void {
  const done = cleanupAfterStored(
    draft.read(),
    draft.revision() === startedRevision,
    replyTray.read(conversationId),
    stored,
  );

  if (done.clearDraft) {
    draft.clear();
  }

  dropComments(conversationId, done.commentIds);
}
