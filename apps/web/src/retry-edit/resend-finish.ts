import type { ChatSendResult } from "../composer/composer-send.ts";
import type { Shown, UnsentStore } from "./resend-unsent-store.ts";

export type ResendOutcome = { kind: "sent" } | { kind: "not_sent"; message: string };

/* hold text before sending, never after; only this operation's record changes */
export function finishResend(
  deps: {
    unsent: Pick<UnsentStore, "settle" | "fail" | "remove">;
    send(text: string, commandId: string, retryOf?: string): ChatSendResult;
  },
  chat: string,
  id: string,
  text: string,
  shown: Shown | null = null,
): ResendOutcome {
  const held = deps.unsent.settle(chat, id, text, shown);
  const sent = deps.send(text, held.record.sendId, held.record.retryOf ?? undefined);

  if (sent.kind === "sent") {
    deps.unsent.remove(chat, id);

    return { kind: "sent" };
  }

  deps.unsent.fail(chat, id, sent.message);

  return { kind: "not_sent", message: sent.message };
}
