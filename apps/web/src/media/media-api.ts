import type { ApiResult } from "../api/api-result.ts";
import { chatPath, queryString, type BlobCall } from "../api/http-call.ts";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";

export type MediaRead = (path: string) => Promise<ApiResult<Blob>>;

export type MediaApi = {
  readMedia(conversationId: string, path: string, rootId?: RootId): Promise<ApiResult<Blob>>;
};

export function createHttpMediaApi(blob: BlobCall): MediaApi {
  return {
    readMedia: (conversationId, path, rootId) =>
      blob(`${chatPath(conversationId, "media")}${queryString({ path, root_id: rootId ?? null })}`),
  };
}
