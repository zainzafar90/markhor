import type { PrComment, PrThread } from "../contract/git/pull-request-conversation-contract.ts";
import type { PrPart } from "../contract/git/pull-request-facts-contract.ts";
import type { PrLineComment, PrWrite } from "../contract/git/pull-request-write-contract.ts";
import { subjectKey } from "../pull-requests/reaction/pr-reaction-model.ts";
import { nowIso } from "./mock-journal.ts";
import type { PrOverlay } from "./mock-pr-write-state.ts";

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
    can_edit: true,
    reactions: [],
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
export function apply(write: PrWrite, overlay: PrOverlay, revision?: number): PrPart[] {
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
        reactions: [],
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
    case "update_branch": {
      return ["header", "checks"];
    }
    case "delete_branch":
    case "revert": {
      return ["header"];
    }
    case "approve_workflows": {
      return ["checks"];
    }
    case "open": {
      overlay.state = write.open ? "open" : "closed";

      return ["header"];
    }
    case "react": {
      return ["conversation"];
    }
    case "reaction": {
      const key = subjectKey(write.subject);

      overlay.reactions.set(key, [
        ...(overlay.reactions.get(key) ?? []),
        [write.content, write.on],
      ]);

      return ["conversation"];
    }
    case "edit_comment": {
      overlay.edits.set(write.comment_id, write.body);

      return ["conversation"];
    }
    case "labels": {
      overlay.labelEdits.push({ add: write.add, remove: write.remove });

      return ["header"];
    }
    case "reviewers": {
      overlay.reviewerEdits.push({
        logins: write.logins,
        teams: write.team_slugs ?? [],
        on: write.on,
      });

      return ["header"];
    }
    case "auto_merge": {
      overlay.autoMerge = write.enabled;

      return ["header"];
    }
  }
}
