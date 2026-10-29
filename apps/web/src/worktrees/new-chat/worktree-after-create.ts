import type { ZenroApi } from "../../api/zenro-api.ts";
import type { ConversationCreatedReply } from "../../contract/conversation-created-contract.ts";
import type { BaseFetch } from "../../contract/worktree-base-contract.ts";
import { workspaceErrorCopy } from "../../errors/workspace-error-copy.ts";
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

/* the server names new branches; a typed name renames after */
export async function finishCreate(
  api: Pick<ZenroApi, "renameBranch">,
  reply: ConversationCreatedReply,
  request: { base?: string; branch?: string },
  envLabel: string,
): Promise<void> {
  const note = baseFetchNote(reply.base_fetch, request.base);

  if (note !== null) {
    setCreateNotice(reply.conversation_id, note);
  }

  if (request.branch === undefined || reply.worktree_id === null || reply.replayed) {
    return;
  }

  const result = await api.renameBranch(reply.worktree_id, request.branch);

  if (result.kind !== "ok") {
    setCreateNotice(
      reply.conversation_id,
      `Couldn't name the branch ${request.branch}. ${workspaceErrorCopy(result, { envLabel })}`,
    );
  }
}
