import type { AppSession } from "../app/app-session.ts";
import { sendChatMessage, type ChatSendResult } from "../composer/composer-send.ts";
import { NO_EXTRAS } from "../send/send-entry.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { resendUnsent } from "./resend-unsent.ts";

/* the real store and outbox; tests pass their own */
export function resendSendDeps(
  session: Pick<AppSession, "outbox" | "sync">,
  store: TranscriptStore,
) {
  return {
    unsent: resendUnsent,
    send: (body: string, commandId: string, retryOf?: string): ChatSendResult =>
      sendChatMessage(
        session,
        store,
        body,
        null,
        retryOf === undefined ? NO_EXTRAS : { ...NO_EXTRAS, retry_of: retryOf },
        commandId,
      ),
  };
}
