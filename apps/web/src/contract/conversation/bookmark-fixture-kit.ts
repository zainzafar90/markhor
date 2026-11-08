import { readBlock, readBlockPage } from "../run/block-contract.ts";
import { readBookmarkChange, readBookmarkList, readBookmarkReply } from "./bookmark-contract.ts";

export const BOOKMARK_READERS: Record<string, (value: unknown) => unknown> = {
  "bookmark-change.json": readBookmarkChange,
  "bookmark-list.json": readBookmarkList,
  "bookmark-reply.json": readBookmarkReply,
  "block-user-bookmarked.json": (value) => readBlock(value, "block"),
  "block-page-queue-skip.json": readBlockPage,
};

/* absent unless message has send time or bookmark */
export const BOOKMARK_OPTIONAL: Record<string, readonly string[]> = {
  "block-user-bookmarked.json": ["sent_at", "bookmarked", "attachments"],
  "block-page.json": ["sent_at", "bookmarked", "facts"],
  "block-page-queue-skip.json": ["queue_skip"],
  "timeline-turns.json": ["bookmarked"],
};
