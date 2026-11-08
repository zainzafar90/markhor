import { retryIdempotent, timerSleep, type Sleep } from "../../api/idempotent-retry.ts";
import type { ConversationCreatedReply } from "../../contract/conversation/conversation-created-contract.ts";
import { workspaceErrorCopy, type CopyContext } from "../../errors/workspace-error-copy.ts";
import type { PrWriteApi } from "../write/pr-write-api.ts";

export type OpenPrChatRequest = {
  projectId: string;
  number: number;
  head: string;
  conversationId: string;
};

export type OpenPrChatOutcome =
  | { kind: "opened"; reply: ConversationCreatedReply }
  | { kind: "failed"; message: string }
  | { kind: "unauthorized" };

export const OPEN_CHAT_NOTE =
  "Checks out this head in a worktree. A new checkout runs the project's setup; a reused checkout does not. Nothing is pushed.";

/* server dedupes by chat id */
export async function openPrChat(
  api: Pick<PrWriteApi, "openPrChat">,
  request: OpenPrChatRequest,
  context: CopyContext,
  sleep: Sleep = timerSleep,
): Promise<OpenPrChatOutcome> {
  const outcome = await retryIdempotent(
    () =>
      api.openPrChat(request.projectId, request.number, {
        conversation_id: request.conversationId,
        head: request.head,
      }),
    sleep,
  );

  if (outcome.kind === "ok") {
    return { kind: "opened", reply: outcome.value };
  }

  if (outcome.kind === "unauthorized") {
    return outcome;
  }

  const failure = outcome.kind === "failed" ? outcome.failure : outcome.last;

  return { kind: "failed", message: workspaceErrorCopy(failure, context) };
}
