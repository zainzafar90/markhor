import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { readFileImage } from "../contract/file-image-contract.ts";
import {
  readFileText,
  readFolderFiles,
  type FileText,
  type FolderFiles,
  type RootId,
} from "../contract/folder-files-contract.ts";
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

function query(entries: Record<string, string | null>): string {
  const params = new URLSearchParams();

  for (const [name, value] of Object.entries(entries)) {
    if (value !== null) {
      params.set(name, value);
    }
  }

  const text = params.toString();

  return text === "" ? "" : `?${text}`;
}

export function createHttpFilesApi(call: HttpCall): FilesApi {
  return {
    listFiles: (conversationId, options) =>
      call(
        "GET",
        `${chatPath(conversationId, "files")}${query({
          root_id: options?.rootId ?? null,
          fresh: options?.fresh ? "true" : null,
        })}`,
        json(readFolderFiles),
      ),
    readFile: (conversationId, path, rootId) =>
      call(
        "GET",
        `${chatPath(conversationId, "file")}${query({ path, root_id: rootId ?? null })}`,
        json(readFileText),
      ),
    readImage: async (conversationId, path, rootId) => {
      const result = await call(
        "GET",
        `${chatPath(conversationId, "image")}${query({ path, root_id: rootId ?? null })}`,
        json(readFileImage),
      );

      return result.kind === "ok" ? { ...result, value: loadedImage(result.value) } : result;
    },
  };
}
