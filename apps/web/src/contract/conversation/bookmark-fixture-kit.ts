import { readBlock, readBlockPage } from "../run/block-contract.ts";
import { readEvent } from "../run/event-contract.ts";
import { readBookmarkChange, readBookmarkList, readBookmarkReply } from "./bookmark-contract.ts";

export const BOOKMARK_READERS: Record<string, (value: unknown) => unknown> = {
  "bookmark-change.json": readBookmarkChange,
  "bookmark-list.json": readBookmarkList,
  "bookmark-reply.json": readBookmarkReply,
  "block-user-bookmarked.json": (value) => readBlock(value, "block"),
  "block-page-queue-skip.json": readBlockPage,
  "block-page-chat-open.json": readBlockPage,
  "block-tool-exit.json": (value) => readBlock(value, "block"),
  "block-tool-background.json": (value) => readBlock(value, "block"),
  "tool-result-exit-envelope.json": readEvent,
  "run-notice-envelope.json": readEvent,
  "run-todos-explained-envelope.json": readEvent,
  "run-notice-compaction-failed-envelope.json": readEvent,
  "run-notice-approval-refused-envelope.json": readEvent,
  "run-notice-auto-resume-stopped-envelope.json": readEvent,
};

/* absent unless message has send time or bookmark */
export const BOOKMARK_OPTIONAL: Record<string, readonly string[]> = {
  "block-user-bookmarked.json": ["sent_at", "bookmarked", "attachments"],
  "block-page.json": ["sent_at", "bookmarked", "facts", "ran_by"],
  "block-page-queue-skip.json": ["queue_skip"],
  "block-tool-exit.json": ["facts", "exit_code"],
  "block-tool-background.json": ["facts", "description", "background"],
  "tool-result-exit-envelope.json": ["exit_code"],
  "timeline-turns.json": ["bookmarked"],
};
