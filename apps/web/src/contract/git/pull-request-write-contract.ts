import { readExact, readUuid } from "../contract-reader.ts";
import type { MergeMethod } from "./git-action-contract.ts";

import {
  PR_REACTIONS,
  PR_SIDES,
  type PrReaction,
  type PrSide,
} from "./pull-request-conversation-contract.ts";
import { readParts, type PrPart } from "./pull-request-facts-contract.ts";

export const PR_VERDICTS = ["comment", "approve", "request_changes"] as const;

export type PrVerdict = (typeof PR_VERDICTS)[number];

export { PR_REACTIONS, type PrReaction };

export type PrReactionSubject =
  | { kind: "comment"; id: string }
  | { kind: "review"; id: string }
  | { kind: "body" };

export type PrLineComment = {
  path: string;
  line: number;
  start_line: number | null;
  side: PrSide;
  body: string;
};

export const PR_HOST_ACTIONS = [
  "update_branch",
  "delete_branch",
  "revert",
  "approve_workflows",
] as const;

export type PrHostActionKind = (typeof PR_HOST_ACTIONS)[number];

/* bodies go on stdin; never retried */
export type PrWrite =
  | { kind: "comment"; body: string }
  | { kind: "reply"; thread_id: string; body: string }
  | { kind: "resolve"; thread_id: string; resolved: boolean }
  | {
      kind: "review";
      verdict: PrVerdict;
      summary: string | null;
      comments: PrLineComment[];
    }
  | { kind: "ready"; ready: boolean }
  | { kind: "edit"; title: string | null; body: string | null }
  | { kind: "rerun" }
  | { kind: PrHostActionKind }
  | { kind: "open"; open: boolean }
  | { kind: "react"; comment_id: string; content: PrReaction }
  | { kind: "reaction"; subject: PrReactionSubject; content: PrReaction; on: boolean }
  | { kind: "edit_comment"; comment_id: string; body: string }
  | { kind: "labels"; add: string[]; remove: string[] }
  | { kind: "reviewers"; logins: string[]; team_slugs?: string[]; on: boolean }
  | { kind: "auto_merge"; enabled: boolean; method: MergeMethod | null };

/* a moved head is pr_head_moved */
/* draft_revision names the draft sent; only it drops */
export type PrWriteRequest = {
  number: number;
  head: string;
  write: PrWrite;
  draft_revision?: number;
};

/* head: the host's head after the write */
export type PrWriteReply = {
  environment_id: string;
  number: number;
  head: string;
  changed: PrPart[];
};

export function readPrLineComment(value: unknown, path: string): PrLineComment {
  const comment = readExact(value, path, ["path", "line", "start_line", "side", "body"]);

  return {
    path: comment.str("path"),
    line: comment.uint("line"),
    start_line: comment.nullableUint("start_line"),
    side: comment.oneOf("side", PR_SIDES),
    body: comment.str("body"),
  };
}

export function readPrWriteReply(value: unknown): PrWriteReply {
  const reply = readExact(value, "pr_write_reply", ["environment_id", "number", "head", "changed"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    number: reply.uint("number"),
    head: reply.str("head"),
    changed: readParts(reply, "changed"),
  };
}

/* ported from T3 Code (MIT): apps/server/src/git/GitManager.ts preparePullRequestThread */
/* moved head is pr_head_moved */
export type OpenPrChat = {
  conversation_id: string;
  head: string;
};

/* client only sends this; tests read fixtures */
export function readOpenPrChat(value: unknown): OpenPrChat {
  const body = readExact(value, "pr_chat", ["conversation_id", "head"]);

  return { conversation_id: readUuid(body, "conversation_id"), head: body.str("head") };
}
