import { chatPath, json, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { readFileImage } from "../contract/workspace/file-image-contract.ts";
import {
  readFileText,
  readFolderFiles,
  type FileText,
  type FolderFiles,
  type RootId,
} from "../contract/workspace/folder-files-contract.ts";
import { loadedImage, type LoadedImage } from "./file-image-loaded.ts";

export type ListOptions = {
  /* null or absent: the chat folder */
  rootId?: RootId;
  /* skips the server's 20 s listing cache */
  fresh?: boolean;
};

export type FilesApi = {
  listFiles(conversationId: string, options?: ListOptions): Promise<ApiResult<FolderFiles>>;
  readFile(conversationId: string, path: string, rootId?: RootId): Promise<ApiResult<FileText>>;
  readImage(conversationId: string, path: string, rootId?: RootId): Promise<ApiResult<LoadedImage>>;
};

export function createHttpFilesApi(call: HttpCall): FilesApi {
  return {
    listFiles: (conversationId, options) =>
      call(
        "GET",
        `${chatPath(conversationId, "files")}${queryString({
          root_id: options?.rootId ?? null,
          fresh: options?.fresh ? "true" : null,
        })}`,
        json(readFolderFiles),
      ),
    readFile: (conversationId, path, rootId) =>
      call(
        "GET",
        `${chatPath(conversationId, "file")}${queryString({ path, root_id: rootId ?? null })}`,
        json(readFileText),
      ),
    readImage: async (conversationId, path, rootId) => {
      const result = await call(
        "GET",
        `${chatPath(conversationId, "image")}${queryString({ path, root_id: rootId ?? null })}`,
        json(readFileImage),
      );

      return result.kind === "ok" ? { ...result, value: loadedImage(result.value) } : result;
    },
  };
}
