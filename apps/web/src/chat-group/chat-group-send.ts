import { retryIdempotent, timerSleep, type Sleep } from "../api/idempotent-retry.ts";
import type { ChatGroupReply } from "../contract/conversation/chat-group-contract.ts";
import type { CreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import type { Failure } from "../errors/workspace-error-copy.ts";
import type { ChatGroupApi } from "./chat-group-api.ts";

export type GroupSendOutcome =
  | { kind: "sent"; reply: ChatGroupReply }
  | { kind: "failed"; failure: Failure }
  | { kind: "unauthorized" };

/* idempotent by ids; every attempt posts the same body */
export async function postChatGroup(
  api: Pick<ChatGroupApi, "createChatGroup">,
  request: CreateChatGroup,
  sleep: Sleep = timerSleep,
): Promise<GroupSendOutcome> {
  const outcome = await retryIdempotent(() => api.createChatGroup(request), sleep);

  if (outcome.kind === "ok") {
    return { kind: "sent", reply: outcome.value };
  }

  if (outcome.kind === "unauthorized") {
    return outcome;
  }

  return { kind: "failed", failure: outcome.kind === "failed" ? outcome.failure : outcome.last };
}
