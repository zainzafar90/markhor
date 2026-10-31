import type { Block } from "../../contract/run/block-contract.ts";
import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";
import { agentChildHint } from "../../conversations/sidebar-agent-children.ts";

/* older history may hold an earlier message */
export function isOpeningMessage(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
  phase: { hasOlder: boolean },
  blockId: string,
): boolean {
  if (phase.hasOlder) {
    return false;
  }

  const first = order.find((id) => get(id)?.kind === "user_text");

  return first === blockId;
}

export function originHint(startedBy: string, chats: readonly ConversationSummary[]): string {
  const parent = chats.find((chat) => chat.conversation_id === startedBy);

  return agentChildHint(parent?.title ?? null);
}
