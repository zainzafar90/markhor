import { persistDraft, readSavedDraft, withDraftLock } from "../../composer/composer-draft.ts";
import type { ComposerText } from "../../composer/use-composer-text.ts";
import { replyTray } from "../../reply-comments/use-reply-comments.ts";
import { restoreEarlierSteer } from "../steer-restore.ts";

/* shown and saved drafts: either may be newer */
export function restoreIntoComposer(
  draft: ComposerText,
  conversationId: string,
  steer: string,
): Promise<boolean> {
  return withDraftLock(conversationId, () => restoreSteer(draft, conversationId, steer));
}

function restoreSteer(draft: ComposerText, conversationId: string, steer: string): boolean {
  return restoreEarlierSteer(
    {
      visible: () => draft.read(),
      readPersisted: () => readSavedDraft(conversationId),
      swapPersisted: (expected, text) => {
        if (readSavedDraft(conversationId) !== expected) {
          return false;
        }

        persistDraft(conversationId, text);

        return true;
      },
      tray: () => replyTray.read(conversationId),
      removeComments: (ids) => {
        for (const id of ids) {
          replyTray.remove(conversationId, id);
        }
      },
      show: (text) => draft.restoreText(text),
    },
    steer,
  );
}
