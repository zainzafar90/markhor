import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readFileEditsReply,
  readFileRenameReply,
  readFileWriteReply,
  type FileCreateRequest,
  type FileEditsReply,
  type FileEditsSettings,
  type FileRenameReply,
  type FileRenameRequest,
  type FileWriteReply,
  type FileWriteRequest,
} from "../contract/workspace/file-write-contract.ts";

const EDITS_PATH = "/v1/settings/file-edits";

/* a save may wait for the folder lock */
const SAVE_TIMEOUT_MS = 30_000;

export type FileEditorApi = {
  writeFile(conversationId: string, request: FileWriteRequest): Promise<ApiResult<FileWriteReply>>;
  createFile(
    conversationId: string,
    request: FileCreateRequest,
  ): Promise<ApiResult<FileWriteReply>>;
  renameFile(
    conversationId: string,
    request: FileRenameRequest,
  ): Promise<ApiResult<FileRenameReply>>;
  getFileEdits(): Promise<ApiResult<FileEditsReply>>;
  setFileEdits(settings: FileEditsSettings): Promise<ApiResult<FileEditsReply>>;
};

export function createHttpFileEditorApi(call: HttpCall): FileEditorApi {
  return {
    writeFile: (conversationId, request) =>
      call(
        "POST",
        chatPath(conversationId, "file"),
        json(readFileWriteReply),
        request,
        SAVE_TIMEOUT_MS,
      ),
    createFile: (conversationId, request) =>
      call(
        "POST",
        chatPath(conversationId, "file/create"),
        json(readFileWriteReply),
        request,
        SAVE_TIMEOUT_MS,
      ),
    renameFile: (conversationId, request) =>
      call(
        "POST",
        chatPath(conversationId, "file/rename"),
        json(readFileRenameReply),
        request,
        SAVE_TIMEOUT_MS,
      ),
    getFileEdits: () => call("GET", EDITS_PATH, json(readFileEditsReply)),
    setFileEdits: (settings) => call("POST", EDITS_PATH, json(readFileEditsReply), settings),
  };
}
