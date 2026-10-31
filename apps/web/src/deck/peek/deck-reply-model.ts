import { NO_EXTRAS } from "../../send/send-entry.ts";
import type { Outbox } from "../../send/send-outbox.ts";

export type ReplyState = { kind: "idle" } | { kind: "sent" } | { kind: "failed"; message: string };

export function replyDraft(text: string, outcome: ReplyState): string {
  return outcome.kind === "sent" ? "" : text;
}

export function queuePeekReply(
  outbox: Pick<Outbox, "send">,
  environmentId: string | null,
  conversationId: string,
  text: string,
): ReplyState {
  if (environmentId === null) {
    return {
      kind: "failed",
      message: "Not sent: still connecting. Try again.",
    };
  }

  try {
    const queued = outbox.send(conversationId, text, environmentId, null, NO_EXTRAS);

    if (queued.storageKey === null) {
      return { kind: "failed", message: "Not sent: this connection closed." };
    }

    return { kind: "sent" };
  } catch (failure) {
    console.error("markhor: could not save the peek reply before posting", failure);
    return {
      kind: "failed",
      message: "Not sent: could not save this reply.",
    };
  }
}
