import type { AppSession } from "../app/app-session.ts";
import { NO_EXTRAS, type SendExtras } from "../send/send-entry.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

export type ChatSendResult = { kind: "sent" } | { kind: "failed"; message: string };

/* sends must show, so leave older windows */
function showLatest(store: TranscriptStore): void {
  const phase = store.phase();

  if (phase.kind === "ready" && phase.window === "history") {
    void store.load();
  }
}

export function sendChatMessage(
  session: Pick<AppSession, "outbox" | "sync">,
  store: TranscriptStore,
  text: string,
  model: string | null = null,
  extras: SendExtras = NO_EXTRAS,
  commandId?: string,
): ChatSendResult {
  /* offline: the cached page names the server */
  const environmentId =
    session.sync.snapshot().environment?.environment_id ?? store.environmentId();

  if (environmentId === null) {
    return { kind: "failed", message: "Not sent: still connecting. Try again in a moment." };
  }

  try {
    session.outbox.send(store.conversationId, text, environmentId, model, extras, commandId);
  } catch (failure) {
    console.error("markhor: could not save the send before posting", failure);
    return { kind: "failed", message: "Not sent: this browser could not save the message first." };
  }

  showLatest(store);

  return { kind: "sent" };
}
