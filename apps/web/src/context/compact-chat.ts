import type { AppSession } from "../app/app-session.ts";
import { sendChatMessage, type ChatSendResult } from "../composer/composer-send.ts";
import { COMPACT_COMMAND } from "../contract/conversation/context-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

/* queued like a message: never mid-turn */
export function compactChat(
  session: Pick<AppSession, "outbox" | "sync">,
  store: TranscriptStore,
): ChatSendResult {
  return sendChatMessage(session, store, COMPACT_COMMAND);
}
