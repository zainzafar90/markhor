import { readExact, readUuid } from "../contract-reader.ts";

export type BookmarkChange = { block_id: string; bookmarked: boolean };

export type BookmarkReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  block_id: string;
  bookmarked: boolean;
};

export type BookmarkEntry = {
  block_id: string;
  ordinal: number;
  prompt: string;
  bookmarked_at: string;
};

/* newest bookmark first */
export type BookmarkList = { environment_id: string; bookmarks: BookmarkEntry[] };

export function readBookmarkChange(value: unknown): BookmarkChange {
  const change = readExact(value, "bookmark_change", ["block_id", "bookmarked"]);

  return { block_id: change.str("block_id"), bookmarked: change.bool("bookmarked") };
}

export function readBookmarkReply(value: unknown): BookmarkReply {
  const reply = readExact(value, "bookmark_reply", [
    "environment_id",
    "replayed",
    "conversation_id",
    "block_id",
    "bookmarked",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    block_id: reply.str("block_id"),
    bookmarked: reply.bool("bookmarked"),
  };
}

function readEntry(value: unknown, path: string): BookmarkEntry {
  const entry = readExact(value, path, ["block_id", "ordinal", "prompt", "bookmarked_at"]);

  return {
    block_id: entry.str("block_id"),
    ordinal: entry.uint("ordinal"),
    prompt: entry.str("prompt"),
    bookmarked_at: entry.str("bookmarked_at"),
  };
}

export function readBookmarkList(value: unknown): BookmarkList {
  const list = readExact(value, "bookmarks", ["environment_id", "bookmarks"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    bookmarks: list
      .list("bookmarks")
      .map((item, index) => readEntry(item, `bookmarks.bookmarks[${index}]`)),
  };
}

/* the event body: the server stores it as the change */
export function readBookmarkedEvent(value: unknown, path: string): BookmarkChange {
  const data = readExact(value, path, ["block_id", "bookmarked"]);

  return { block_id: data.str("block_id"), bookmarked: data.bool("bookmarked") };
}
