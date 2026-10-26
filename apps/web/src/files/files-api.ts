import { json, type HttpCall } from "../api/http-call.ts";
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
  /* absent until the server has an image read; replies then show no repo images */
  readImage?(conversationId: string, path: string): Promise<ApiResult<Blob>>;
};

function chat(conversationId: string, action: string): string {
  return `/v1/conversations/${encodeURIComponent(conversationId)}/${action}`;
}

export function createHttpFilesApi(call: HttpCall): FilesApi {
  return {
    listFiles: (conversationId) =>
      call("GET", chat(conversationId, "files"), json(readFolderFiles)),
    readFile: (conversationId, path) =>
      call(
        "GET",
        `${chat(conversationId, "file")}?${new URLSearchParams({ path })}`,
        json(readFileText),
      ),
  };
}
