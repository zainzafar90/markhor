import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readBookmarkList,
  readBookmarkReply,
  type BookmarkChange,
  type BookmarkList,
  type BookmarkReply,
} from "../contract/bookmark-contract.ts";

export type BookmarkApi = {
  setBookmark(conversationId: string, change: BookmarkChange): Promise<ApiResult<BookmarkReply>>;
  listBookmarks(conversationId: string): Promise<ApiResult<BookmarkList>>;
};

function path(conversationId: string): string {
  return `/v1/conversations/${encodeURIComponent(conversationId)}/bookmarks`;
}

export function createHttpBookmarkApi(call: HttpCall): BookmarkApi {
  return {
    setBookmark: (conversationId, change) =>
      call("POST", path(conversationId), json(readBookmarkReply), change),
    listBookmarks: (conversationId) => call("GET", path(conversationId), json(readBookmarkList)),
  };
}
