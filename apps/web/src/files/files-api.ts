import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readFileText,
  readFolderFiles,
  type FileText,
  type FolderFiles,
} from "../contract/folder-files-contract.ts";

export type FilesApi = {
  listFiles(conversationId: string): Promise<ApiResult<FolderFiles>>;
  readFile(conversationId: string, path: string): Promise<ApiResult<FileText>>;
  /* absent until the server has an image read */
  readImage?(conversationId: string, path: string): Promise<ApiResult<Blob>>;
};

export function createHttpFilesApi(call: HttpCall): FilesApi {
  return {
    listFiles: (conversationId) =>
      call("GET", chatPath(conversationId, "files"), json(readFolderFiles)),
    readFile: (conversationId, path) =>
      call(
        "GET",
        `${chatPath(conversationId, "file")}?${new URLSearchParams({ path })}`,
        json(readFileText),
      ),
  };
}
