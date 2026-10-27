import { persistDraft, readSavedDraft } from "../composer/composer-draft.ts";
import type { ComposerText } from "../composer/use-composer-text.ts";
import { replyTray } from "../reply-comments/use-reply-comments.ts";
import { restoreEarlierSteer } from "./steer-restore.ts";

/* works from the shown and the saved draft: either may hold newer text */
export function restoreIntoComposer(
  draft: ComposerText,
  conversationId: string,
  steer: string,
): boolean {
  return restoreEarlierSteer(
    {
      visible: () => draft.read(),
      readPersisted: () => readSavedDraft(conversationId),
      writePersisted: (text) => persistDraft(conversationId, text),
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
