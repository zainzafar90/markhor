import type { ApiResult } from "../api/api-result.ts";
import type { CreateConversation } from "../contract/conversation/conversation-contract.ts";
import type { ConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import type { PrComment, PrThread } from "../contract/git/pull-request-conversation-contract.ts";
import type { PrDraftList } from "../contract/git/pull-request-draft-contract.ts";
import type { PrPart } from "../contract/git/pull-request-facts-contract.ts";
import type { PrLineComment, PrWrite } from "../contract/git/pull-request-write-contract.ts";
import type { PrWriteApi } from "../pull-requests/write/pr-write-api.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { announcePr } from "./mock-pr-announce.ts";
import { sceneFor } from "./mock-pr-api.ts";
import { REPO } from "./mock-pr-scenes.ts";
import { overlayOf, type PrOverlay } from "./mock-pr-write-state.ts";
import { ok, rejection, type RunAsync } from "./mock-reply.ts";

let serial = 0;

function commentOf(body: string): PrComment {
  serial += 1;

  return {
    id: `mock-comment-${serial}`,
    author: "zain",
    bot: false,
    body,
    body_cut: false,
    created_at: nowIso(),
    url: null,
  };
}

function threadOf(line: PrLineComment): PrThread {
  serial += 1;

  return {
    id: `mock-thread-${serial}`,
    path: line.path,
    line: line.line,
    start_line: line.start_line,
    side: line.side,
    outdated: false,
    resolved: false,
    can_resolve: true,
    comments: [commentOf(line.body)],
    comments_cut: { shown: 1, total: 1 },
  };
}

const VERDICTS = {
  comment: "commented",
  approve: "approved",
  request_changes: "changes_requested",
} as const;

/* the server drops the draft that was sent */
function dropDraft(
  overlay: PrOverlay,
  kind: string,
  threadId: string | null,
  revision: number | undefined,
): void {
  overlay.drafts = overlay.drafts.filter(
    (each) =>
      each.draft.kind !== kind || each.draft.thread_id !== threadId || each.revision !== revision,
  );
}

/* the part list the server would report */
function apply(write: PrWrite, overlay: PrOverlay, revision?: number): PrPart[] {
  switch (write.kind) {
    case "comment": {
      overlay.comments.push(commentOf(write.body));
      dropDraft(overlay, "comment", null, revision);

      return ["conversation"];
    }
    case "reply": {
      const replies = overlay.replies.get(write.thread_id) ?? [];

      overlay.replies.set(write.thread_id, [...replies, commentOf(write.body)]);
      dropDraft(overlay, "reply", write.thread_id, revision);

      return ["conversation"];
    }
    case "resolve": {
      overlay.resolved.set(write.thread_id, write.resolved);

      return ["conversation"];
    }
    case "review": {
      serial += 1;
      overlay.reviews.push({
        id: `mock-review-${serial}`,
        author: "zain",
        bot: false,
        verdict: VERDICTS[write.verdict],
        body: write.summary ?? "",
        body_cut: false,
        submitted_at: nowIso(),
      });
      overlay.threads.push(...write.comments.map(threadOf));
      dropDraft(overlay, "review", null, revision);

      return ["header", "conversation"];
    }
    case "ready": {
      overlay.state = write.ready ? "open" : "draft";

      return ["header"];
    }
    case "edit": {
      overlay.title = write.title ?? overlay.title;
      overlay.body = write.body ?? overlay.body;

      return ["header"];
    }
    case "rerun": {
      overlay.rerun = true;

      return ["checks"];
    }
    case "open": {
      overlay.state = write.open ? "open" : "closed";

      return ["header"];
    }
  }
}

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
