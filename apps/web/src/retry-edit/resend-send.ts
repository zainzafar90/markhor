import type { AppSession } from "../app/app-session.ts";
import { sendChatMessage, type ChatSendResult } from "../composer/composer-send.ts";
import { NO_EXTRAS } from "../send/send-entry.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { resendUnsent } from "./resend-unsent.ts";

/* real store and outbox; tests pass their own */
export function resendSendDeps(
  session: Pick<AppSession, "outbox" | "sync">,
  store: TranscriptStore,
) {
  return {
    unsent: resendUnsent,
    send: (
      body: string,
      commandId: string,
      retryOf?: string,
      attachments: readonly string[] = [],
      extras: { imagesAsFiles: boolean } = { imagesAsFiles: false },
    ): ChatSendResult =>
      sendChatMessage(
        session,
        store,
        body,
        null,
        {
          ...NO_EXTRAS,
          attachments: [...attachments],
          images_as_files: extras.imagesAsFiles,
          ...(retryOf !== undefined && { retry_of: retryOf }),
        },
        commandId,
      ),
  };
}
