import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { EmptyCandidate } from "./reusable-empty-chat.ts";
import type { CreationRequest, CreationState } from "./use-conversation-creator.ts";

/* the list has no empty flag, so track this session's creations */
const created = new Map<string, { request: CreationRequest; pending: boolean }>();
const sent = new Set<string>();

export function recordCreated(id: string, request: CreationRequest): void {
  created.set(id, { request, pending: true });
}

export function recordSettled(id: string): void {
  const entry = created.get(id);

  if (entry !== undefined) {
    entry.pending = false;
  }
}

/* called by the outbox on every send */
export function markChatSent(id: string): void {
  sent.add(id);
}

export function emptyCandidates(
  envKey: string,
  creations: ReadonlyMap<string, CreationState>,
  chats: readonly ConversationSummary[] | undefined,
): EmptyCandidate[] {
  return [...created.entries()]
    .filter(([, entry]) => entry.request.envKey === envKey)
    .map(([id, entry]) => ({
      id,
      request: entry.request,
      creating: entry.pending,
      failed: creations.get(id)?.kind === "failed",
      sent: sent.has(id),
      summary: chats?.find((chat) => chat.conversation_id === id) ?? null,
    }));
}
