import type { ConversationCreatedReply } from "../../contract/conversation/conversation-created-contract.ts";
import type { BaseFetch } from "../../contract/git/worktree-base-contract.ts";
import { setCreateNotice } from "./worktree-create-notices.ts";

/* only a fallback is worth a line */
export function baseFetchNote(
  fetch: BaseFetch | undefined,
  base: string | undefined,
): string | null {
  if (fetch?.outcome !== "fell_back") {
    return null;
  }

  const from = base === undefined ? "the base" : base;

  return `Couldn't fetch ${from} (${fetch.reason}), so this started from your local copy.`;
}

export function finishCreate(reply: ConversationCreatedReply, request: { base?: string }): void {
  const note = baseFetchNote(reply.base_fetch, request.base);

  if (note !== null) {
    setCreateNotice(reply.conversation_id, note);
  }
}
