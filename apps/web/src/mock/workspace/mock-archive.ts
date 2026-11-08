import type {
  ArchiveConversation,
  ArchiveReply,
} from "../../contract/conversation/conversation-archive-contract.ts";
import type { WorktreeRemoval } from "../../contract/git/worktree-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { setWorktreeState, tryRemoveWorktree } from "./mock-worktrees.ts";
import { liveWorktreeOf } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

function reply(
  journal: MockJournal,
  conversationId: string,
  archived: boolean,
  replayed: boolean,
  worktree: WorktreeRemoval | null,
): ApiResult<ArchiveReply> {
  return ok(200, {
    environment_id: journal.environmentId,
    replayed,
    conversation_id: conversationId,
    archived,
    worktree,
  });
}

/* a kept or unasked active worktree is abandoned */
export function archiveMock(
  journal: MockJournal,
  conversationId: string,
  body: ArchiveConversation,
): ApiResult<ArchiveReply> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  if (conversation.archivedAt !== null) {
    return reply(journal, conversationId, true, true, null);
  }

  conversation.archivedAt = new Date().toISOString();
  emitWorkspace(journal, conversationId, { type: "conversation.archived", data: {} });

  const worktree = liveWorktreeOf(journal.workspace, conversationId);

  if (!worktree) {
    return reply(journal, conversationId, true, false, null);
  }

  const removal = body.remove_worktree ? tryRemoveWorktree(journal, worktree) : null;

  if (removal?.outcome !== "removed" && worktree.state === "active") {
    setWorktreeState(journal, worktree, "abandoned");
  }

  return reply(journal, conversationId, true, false, removal);
}

export function unarchiveMock(
  journal: MockJournal,
  conversationId: string,
): ApiResult<ArchiveReply> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  if (conversation.archivedAt === null) {
    return reply(journal, conversationId, false, true, null);
  }

  conversation.archivedAt = null;
  emitWorkspace(journal, conversationId, { type: "conversation.unarchived", data: {} });

  const worktree = liveWorktreeOf(journal.workspace, conversationId);

  if (worktree?.state === "abandoned") {
    setWorktreeState(journal, worktree, "active");
  }

  return reply(journal, conversationId, false, false, null);
}
