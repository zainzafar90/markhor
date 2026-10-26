import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { ChatGroupReply } from "../contract/chat-group-contract.ts";
import type { CreateChatGroup } from "../contract/chat-group-request-contract.ts";
import type { Failure } from "../errors/workspace-error-copy.ts";
import type { ChatGroupApi } from "./fan-out-api.ts";

export type GroupSendOutcome =
  | { kind: "sent"; reply: ChatGroupReply }
  | { kind: "failed"; failure: Failure }
  | { kind: "unauthorized" };

const MAX_ATTEMPTS = 8;

const RETRYABLE = ["persistence_failed", "rate_limited"];

export function isUnknownOutcome(result: Failure): boolean {
  return result.kind === "unknown" || RETRYABLE.includes(result.error.error);
}

/* idempotent by ids; every attempt posts the same body */
export async function postChatGroup(
  api: Pick<ChatGroupApi, "createChatGroup">,
  request: CreateChatGroup,
  sleep: (ms: number) => Promise<void> = (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
): Promise<GroupSendOutcome> {
  let last: Failure = { kind: "unknown", reason: "no attempt was made" };

  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt += 1) {
    const result = await api.createChatGroup(request);

    if (result.kind === "ok") {
      return { kind: "sent", reply: result.value };
    }

    last = result;

    if (result.kind === "rejected" && result.status === 401) {
      return { kind: "unauthorized" };
    }

    if (!isUnknownOutcome(result)) {
      return { kind: "failed", failure: result };
    }

    const retryAfter = result.kind === "rejected" ? result.retryAfterMs : null;

    await sleep(retryAfter ?? backoffDelayMs(attempt));
  }

  return { kind: "failed", failure: last };
}
