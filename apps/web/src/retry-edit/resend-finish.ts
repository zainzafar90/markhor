import type { ChatSendResult } from "../composer/composer-send.ts";
import type { UnsentStore } from "./resend-unsent-store.ts";

export type ResendOutcome = { kind: "sent" } | { kind: "not_sent"; message: string };

/* hold text before sending, never after */
export function finishResend(
  deps: {
    unsent: Pick<UnsentStore, "hold" | "fail" | "clear">;
    send(text: string, commandId: string): ChatSendResult;
  },
  conversationId: string,
  text: string,
): ResendOutcome {
  const { sendId } = deps.unsent.hold(conversationId, text);
  const sent = deps.send(text, sendId);

  if (sent.kind === "sent") {
    deps.unsent.clear(conversationId);

    return { kind: "sent" };
  }

  deps.unsent.fail(conversationId, sent.message);

  return { kind: "not_sent", message: sent.message };
}
