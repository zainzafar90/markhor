import type {
  ConversationCreatedReply,
  ConversationMode,
} from "../contract/conversation-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import { describeFailure, type ZenroApi } from "../api/zenro-api.ts";

export type CreateOutcome =
  | { kind: "created"; reply: ConversationCreatedReply }
  | { kind: "failed"; message: string }
  | { kind: "unauthorized" };

const MAX_ATTEMPTS = 8;

/* where a new chat lives; projectless keeps a scratch folder */
export type ChatPlacement = { projectId: string | null; mode: ConversationMode | null };

export const PROJECTLESS: ChatPlacement = { projectId: null, mode: null };

function isUnknownOutcome(result: Awaited<ReturnType<ZenroApi["createConversation"]>>): boolean {
  if (result.kind === "unknown") {
    return true;
  }

  return (
    result.kind === "rejected" &&
    ["persistence_failed", "rate_limited"].includes(result.error.error)
  );
}

/* idempotent by id; retries keep the id */
export async function createConversation(
  api: Pick<ZenroApi, "createConversation">,
  conversationId: string,
  harness: Harness | null,
  placement: ChatPlacement = PROJECTLESS,
  sleep: (ms: number) => Promise<void> = (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
): Promise<CreateOutcome> {
  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt += 1) {
    const result = await api.createConversation({
      conversation_id: conversationId,
      title: null,
      cwd: null,
      harness,
      project_id: placement.projectId,
      mode: placement.mode,
    });

    if (result.kind === "ok") {
      return { kind: "created", reply: result.value };
    }

    if (result.kind === "rejected" && result.status === 401) {
      return { kind: "unauthorized" };
    }

    if (!isUnknownOutcome(result)) {
      return { kind: "failed", message: describeFailure(result) };
    }

    const retryAfter = result.kind === "rejected" ? result.retryAfterMs : null;

    await sleep(retryAfter ?? backoffDelayMs(attempt));
  }

  return { kind: "failed", message: "the server did not confirm the new conversation" };
}
