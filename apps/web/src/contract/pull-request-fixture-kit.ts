import { readEvent } from "./event-contract.ts";
import { readPrDraftList } from "./pull-request-draft-contract.ts";
import { readPrDetail, readPrPatchReply } from "./pull-request-detail-contract.ts";
import { readPrList } from "./pull-request-list-contract.ts";
import { readPrWriteReply, readPrWriteRequest } from "./pull-request-write-contract.ts";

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
  "pr-write-open.json": readPrWriteRequest,
  "reply-pr-write.json": readPrWriteReply,
  "reply-pr-drafts.json": readPrDraftList,
  "pending-event-pr-updated.json": readEvent,
};
