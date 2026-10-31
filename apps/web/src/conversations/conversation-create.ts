import type { ConversationMode } from "../contract/conversation/conversation-contract.ts";
import type { ConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { retryIdempotent, timerSleep, type Sleep } from "../api/idempotent-retry.ts";
import { describeFailure, type MarkhorApi } from "../api/markhor-api.ts";

export type CreateOutcome =
  | { kind: "created"; reply: ConversationCreatedReply }
  | { kind: "failed"; message: string }
  | { kind: "unauthorized" };

/* where a new chat lives; projectless keeps a scratch folder */
export type ChatPlacement = {
  projectId: string | null;
  mode: ConversationMode | null;
  /* acp chats only: which configured agent */
  acpAgent?: string;
  /* worktree chats: the ref to branch from */
  base?: string;
  branch?: string;
  /* worktree chats: continue in this idle worktree */
  reuseWorktree?: string;
};

export const PROJECTLESS: ChatPlacement = { projectId: null, mode: null };

/* idempotent by id; retries keep the id */
export async function createConversation(
  api: Pick<MarkhorApi, "createConversation">,
  conversationId: string,
  harness: Harness | null,
  placement: ChatPlacement = PROJECTLESS,
  sleep: Sleep = timerSleep,
): Promise<CreateOutcome> {
  const outcome = await retryIdempotent(
    () =>
      api.createConversation({
        conversation_id: conversationId,
        title: null,
        cwd: null,
        harness,
        ...(placement.acpAgent === undefined ? {} : { acp_agent: placement.acpAgent }),
        project_id: placement.projectId,
        mode: placement.mode,
        ...(placement.base === undefined ? {} : { base: placement.base }),
        ...(placement.branch === undefined ? {} : { branch: placement.branch }),
        ...(placement.reuseWorktree === undefined
          ? {}
          : { reuse_worktree: placement.reuseWorktree }),
      }),
    sleep,
  );

  if (outcome.kind === "ok") {
    return { kind: "created", reply: outcome.value };
  }

  if (outcome.kind === "unauthorized") {
    return outcome;
  }

  if (outcome.kind === "failed") {
    return { kind: "failed", message: describeFailure(outcome.failure) };
  }

  return { kind: "failed", message: "the server did not confirm the new conversation" };
}
