import { readExact, readUuid } from "../contract-reader.ts";
import { readRemoval, type WorktreeRemoval } from "../git/worktree-contract.ts";

export type ArchiveConversation = { remove_worktree: boolean };

/* worktree: null unless removal was asked */
export type ArchiveReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  archived: boolean;
  worktree: WorktreeRemoval | null;
};

export function readArchiveConversation(value: unknown): ArchiveConversation {
  const body = readExact(value, "archive", [], ["remove_worktree"]);

  return {
    remove_worktree:
      body.raw("remove_worktree") === undefined ? false : body.bool("remove_worktree"),
  };
}

export function readArchiveReply(value: unknown): ArchiveReply {
  const reply = readExact(value, "archived", [
    "environment_id",
    "replayed",
    "conversation_id",
    "archived",
    "worktree",
  ]);
  const worktree = reply.raw("worktree");

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    archived: reply.bool("archived"),
    worktree: worktree === null ? null : readRemoval(worktree, "archived.worktree", []).removal,
  };
}
