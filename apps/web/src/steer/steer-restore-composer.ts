import { persistDraft, readSavedDraft } from "../composer/composer-draft.ts";
import type { ComposerText } from "../composer/use-composer-text.ts";
import { replyTray } from "../reply-comments/use-reply-comments.ts";
import { restoreEarlierSteer } from "./steer-restore.ts";

/* works from the saved draft: another tab may have newer text */
export function restoreIntoComposer(
  draft: ComposerText,
  conversationId: string,
  steer: string,
): boolean {
  return restoreEarlierSteer(
    {
      readPersisted: () => readSavedDraft(conversationId),
      writePersisted: (text) => persistDraft(conversationId, text),
      tray: () => replyTray.read(conversationId),
      clearTray: () => replyTray.clear(conversationId),
      show: (text) => draft.restoreText(text),
    },
    steer,
  );
}
