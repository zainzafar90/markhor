import type { ChatSendResult } from "../composer/composer-send.ts";
import type { Shown, UnsentStore } from "./resend-unsent-store.ts";

export type ResendOutcome = { kind: "sent" } | { kind: "not_sent"; message: string };

/* hold text before sending; touch only this record */
export function finishResend(
  deps: {
    unsent: Pick<UnsentStore, "settle" | "fail" | "remove">;
    send(
      text: string,
      commandId: string,
      retryOf?: string,
      attachments?: readonly string[],
      extras?: { imagesAsFiles: boolean },
    ): ChatSendResult;
  },
  chat: string,
  id: string,
  text: string,
  shown: Shown | null = null,
): ResendOutcome {
  const held = deps.unsent.settle(chat, id, text, shown);
  const { sendId, retryOf, attachments, imagesAsFiles } = held.record;
  const sent = deps.send(text, sendId, retryOf ?? undefined, attachments, { imagesAsFiles });

  if (sent.kind === "sent") {
    deps.unsent.remove(chat, id);

    return { kind: "sent" };
  }

  deps.unsent.fail(chat, id, sent.message);

  return { kind: "not_sent", message: sent.message };
}
