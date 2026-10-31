import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readBookmarkList,
  readBookmarkReply,
  type BookmarkChange,
  type BookmarkList,
  type BookmarkReply,
} from "../contract/conversation/bookmark-contract.ts";

export type BookmarkApi = {
  setBookmark(conversationId: string, change: BookmarkChange): Promise<ApiResult<BookmarkReply>>;
  listBookmarks(conversationId: string): Promise<ApiResult<BookmarkList>>;
};

export function createHttpBookmarkApi(call: HttpCall): BookmarkApi {
  return {
    setBookmark: (conversationId, change) =>
      call("POST", chatPath(conversationId, "bookmarks"), json(readBookmarkReply), change),
    listBookmarks: (conversationId) =>
      call("GET", chatPath(conversationId, "bookmarks"), json(readBookmarkList)),
  };
}
