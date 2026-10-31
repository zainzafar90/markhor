import type { ApiResult } from "../../api/markhor-api.ts";
import type { CreateConversation } from "../../contract/conversation/conversation-contract.ts";
import type { BaseFetch } from "../../contract/git/worktree-base-contract.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { listMockReusable } from "./mock-worktree-config.ts";
import type { MockWorktree } from "./mock-workspace-state.ts";

/* a worktree this chat may continue in; null: no reuse asked */
export function reusableFor(
  journal: MockJournal,
  body: CreateConversation,
): ApiResult<MockWorktree | null> {
  if (body.reuse_worktree === undefined) {
    return ok(200, null);
  }

  const offered = body.project_id === null ? null : listMockReusable(journal, body.project_id);
  const found =
    offered?.kind === "ok"
      ? offered.value.worktrees.find((each) => each.worktree_id === body.reuse_worktree)
      : undefined;
  const worktree = journal.workspace.worktrees.get(body.reuse_worktree);

  return found && worktree
    ? ok(200, worktree)
    : rejection(journal, "invalid", "that worktree is in use or no longer reusable");
}

export function continueInWorktree(conversation: MockConversation, worktree: MockWorktree): void {
  worktree.state = "active";
  worktree.conversation_id = conversation.id;
  conversation.worktreeId = worktree.worktree_id;
  conversation.cwd = worktree.path;
}

/* demo outcomes: a remote tip fetches, one ref is offline */
export function mockBaseFetch(base: string | undefined): BaseFetch {
  if (base === "origin/release-2.4") {
    return { outcome: "fell_back", reason: "could not reach origin (offline)" };
  }

  return base?.startsWith("origin/") === true ? { outcome: "fetched" } : { outcome: "no_upstream" };
}
