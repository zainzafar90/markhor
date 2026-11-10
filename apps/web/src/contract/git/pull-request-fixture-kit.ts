import { readEvent } from "../run/event-contract.ts";
import { readPrDraftList } from "./pull-request-draft-contract.ts";
import { readPrDetail, readPrPatchReply } from "./pull-request-detail-contract.ts";
import { readPrList } from "./pull-request-list-contract.ts";
import { MERGE_METHODS } from "./git-action-contract.ts";
import { fail, readExact, readTag } from "../contract-reader.ts";
import { readNames } from "./pull-request-facts-contract.ts";
import {
  PR_REACTIONS,
  PR_VERDICTS,
  readOpenPrChat,
  readPrLineComment,
  readPrWriteReply,
  type PrReactionSubject,
  type PrWrite,
  type PrWriteRequest,
} from "./pull-request-write-contract.ts";

function readSubject(value: unknown, path: string): PrReactionSubject {
  const kind = readTag(value, path, "kind");

  if (kind === "body") {
    readExact(value, path, ["kind"]);

    return { kind };
  }

  if (kind === "comment" || kind === "review") {
    return { kind, id: readExact(value, path, ["kind", "id"]).str("id") };
  }

  return fail(`${path}.kind`, `unknown reaction subject "${kind}"`);
}

function readWrite(value: unknown, path: string): PrWrite {
  const kind = readTag(value, path, "kind");
  const only = (keys: readonly string[]) => readExact(value, path, ["kind", ...keys]);

  switch (kind) {
    case "comment": {
      return { kind, body: only(["body"]).str("body") };
    }
    case "reply": {
      const reply = only(["thread_id", "body"]);

      return { kind, thread_id: reply.str("thread_id"), body: reply.str("body") };
    }
    case "resolve": {
      const resolve = only(["thread_id", "resolved"]);

      return { kind, thread_id: resolve.str("thread_id"), resolved: resolve.bool("resolved") };
    }
    case "review": {
      const review = only(["verdict", "summary", "comments"]);

      return {
        kind,
        verdict: review.oneOf("verdict", PR_VERDICTS),
        summary: review.nullableStr("summary"),
        comments: review
          .list("comments")
          .map((item, index) => readPrLineComment(item, `${path}.comments[${index}]`)),
      };
    }
    case "ready": {
      return { kind, ready: only(["ready"]).bool("ready") };
    }
    case "edit": {
      const edit = only(["title", "body"]);

      return { kind, title: edit.nullableStr("title"), body: edit.nullableStr("body") };
    }
    case "rerun":
    case "update_branch":
    case "delete_branch":
    case "revert":
    case "approve_workflows": {
      only([]);

      return { kind };
    }
    case "open": {
      return { kind, open: only(["open"]).bool("open") };
    }
    case "react": {
      const react = only(["comment_id", "content"]);

      return {
        kind,
        comment_id: react.str("comment_id"),
        content: react.oneOf("content", PR_REACTIONS),
      };
    }
    case "reaction": {
      const react = only(["subject", "content", "on"]);

      return {
        kind,
        subject: readSubject(react.raw("subject"), `${path}.subject`),
        content: react.oneOf("content", PR_REACTIONS),
        on: react.bool("on"),
      };
    }
    case "edit_comment": {
      const edit = only(["comment_id", "body"]);

      return { kind, comment_id: edit.str("comment_id"), body: edit.str("body") };
    }
    case "labels": {
      const labels = only(["add", "remove"]);

      return { kind, add: readNames(labels, "add"), remove: readNames(labels, "remove") };
    }
    case "reviewers": {
      const people = only(["logins", "on"]);
      const teams = people.raw("team_slugs") === undefined ? [] : readNames(people, "team_slugs");

      return {
        kind,
        logins: readNames(people, "logins"),
        ...(teams.length > 0 && { team_slugs: teams }),
        on: people.bool("on"),
      };
    }
    case "auto_merge": {
      const auto = only(["enabled", "method"]);

      return {
        kind,
        enabled: auto.bool("enabled"),
        method: auto.nullableOneOf("method", MERGE_METHODS),
      };
    }
    default: {
      return fail(`${path}.kind`, `unknown PR write "${kind}"`);
    }
  }
}

/* client only sends this; tests read fixtures */
export function readPrWriteRequest(value: unknown): PrWriteRequest {
  const request = readExact(value, "pr_write", ["number", "head", "write"], ["draft_revision"]);
  const revision = request.raw("draft_revision");

  return {
    number: request.uint("number"),
    head: request.str("head"),
    write: readWrite(request.raw("write"), "pr_write.write"),
    ...(revision !== undefined && { draft_revision: request.uint("draft_revision") }),
  };
}

export const PULL_REQUEST_READERS: Record<string, (value: unknown) => unknown> = {
  "reply-pr-list.json": readPrList,
  "reply-pr-detail.json": readPrDetail,
  "reply-pr-detail-degraded.json": readPrDetail,
  "reply-pr-patch.json": readPrPatchReply,
  "reply-pr-patch-too-large.json": readPrPatchReply,
  "pr-write-comment.json": readPrWriteRequest,
  "pr-write-reply.json": readPrWriteRequest,
  "pr-write-resolve.json": readPrWriteRequest,
  "pr-write-review.json": readPrWriteRequest,
  "pr-write-ready.json": readPrWriteRequest,
  "pr-write-edit.json": readPrWriteRequest,
  "pr-write-rerun.json": readPrWriteRequest,
  "pr-write-update-branch.json": readPrWriteRequest,
  "pr-write-delete-branch.json": readPrWriteRequest,
  "pr-write-revert.json": readPrWriteRequest,
  "pr-write-approve-workflows.json": readPrWriteRequest,
  "pr-write-open.json": readPrWriteRequest,
  "pr-write-react.json": readPrWriteRequest,
  "pr-write-reaction.json": readPrWriteRequest,
  "pr-write-edit-comment.json": readPrWriteRequest,
  "pr-write-auto-merge.json": readPrWriteRequest,
  "pr-write-labels.json": readPrWriteRequest,
  "pr-write-reviewers.json": readPrWriteRequest,
  "pr-chat-open.json": readOpenPrChat,
  "reply-pr-write.json": readPrWriteReply,
  "reply-pr-drafts.json": readPrDraftList,
  "event-pr-updated.json": readEvent,
};
