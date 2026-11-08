import type { ApiResult } from "../api/api-result.ts";
import type { CreateConversation } from "../contract/conversation/conversation-contract.ts";
import type { ConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import type { PrDraftList } from "../contract/git/pull-request-draft-contract.ts";
import type { PrWriteApi } from "../pull-requests/write/pr-write-api.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { announcePr } from "./mock-pr-announce.ts";
import { sceneFor } from "./mock-pr-api.ts";
import { REPO } from "./mock-pr-scenes.ts";
import { apply } from "./mock-pr-write-apply.ts";
import { overlayOf } from "./mock-pr-write-state.ts";
import { ok, rejection, type RunAsync } from "./mock-reply.ts";

function listOf(journal: MockJournal, number: number): PrDraftList {
  return {
    environment_id: journal.environmentId,
    repo: REPO,
    number,
    drafts: [...overlayOf(journal, number).drafts],
  };
}

type CreateChat = (body: CreateConversation) => ApiResult<ConversationCreatedReply>;

export function mockPrWriteApi(
  journal: MockJournal,
  read: RunAsync,
  write: RunAsync,
  createChat: CreateChat,
): PrWriteApi {
  return {
    openPrChat: (projectId, number, body) =>
      write(() => {
        const scene = sceneFor(journal, number);

        if (scene.header.head_sha !== body.head) {
          return rejection(
            journal,
            "pr_head_moved",
            "The pull request has new commits since you looked.",
          );
        }

        return createChat({
          conversation_id: body.conversation_id,
          title: `PR #${number} ${scene.header.title}`,
          cwd: null,
          harness: null,
          project_id: projectId,
          mode: "worktree",
        });
      }),
    writePr: (_projectId, request) =>
      write(() => {
        const live = sceneFor(journal, request.number).header.head_sha;

        if (live !== request.head) {
          return rejection(
            journal,
            "pr_head_moved",
            "The pull request has new commits since you looked.",
          );
        }

        const changed = apply(
          request.write,
          overlayOf(journal, request.number),
          request.draft_revision,
        );

        announcePr(journal, request.number, live, changed);

        return ok(200, {
          environment_id: journal.environmentId,
          number: request.number,
          head: live,
          changed,
        });
      }),
    getPrDrafts: (_projectId, number) => read(() => ok(200, listOf(journal, number))),
    putPrDraft: (_projectId, number, draft) =>
      write(() => {
        const overlay = overlayOf(journal, number);
        const same = (each: (typeof overlay.drafts)[number]): boolean =>
          each.draft.kind === draft.kind && each.draft.thread_id === draft.thread_id;

        const revision = (overlay.drafts.find(same)?.revision ?? 0) + 1;

        overlay.drafts = [
          ...overlay.drafts.filter((each) => !same(each)),
          { updated_at: nowIso(), revision, draft },
        ];

        return ok(200, listOf(journal, number));
      }),
    discardPrDraft: (_projectId, number, key) =>
      write(() => {
        const overlay = overlayOf(journal, number);

        overlay.drafts = overlay.drafts.filter(
          (each) => each.draft.kind !== key.kind || each.draft.thread_id !== key.thread_id,
        );

        return ok(200, listOf(journal, number));
      }),
  };
}
