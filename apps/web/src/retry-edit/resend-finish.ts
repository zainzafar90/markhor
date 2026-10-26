import type { ChatSendResult } from "../composer/composer-send.ts";
import type { UnsentStore } from "./resend-unsent-store.ts";

export type ResendOutcome = { kind: "sent" } | { kind: "not_sent"; message: string };

/* the rewind is done: keep the text until the send is saved */
export function finishResend(
  deps: {
    unsent: Pick<UnsentStore, "hold" | "fail" | "clear">;
    send(text: string): ChatSendResult;
  },
  conversationId: string,
  text: string,
): ResendOutcome {
  deps.unsent.hold(conversationId, text);

  const sent = deps.send(text);

  if (sent.kind === "sent") {
    deps.unsent.clear(conversationId);

    return { kind: "sent" };
  }

  deps.unsent.fail(conversationId, sent.message);

  return { kind: "not_sent", message: sent.message };
}
