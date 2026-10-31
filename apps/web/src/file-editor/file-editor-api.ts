import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readFileEditsReply,
  readFileWriteReply,
  type FileEditsReply,
  type FileEditsSettings,
  type FileWriteReply,
  type FileWriteRequest,
} from "../contract/workspace/file-write-contract.ts";

const EDITS_PATH = "/v1/settings/file-edits";

/* a save may wait for the folder lock */
const SAVE_TIMEOUT_MS = 30_000;

export type FileEditorApi = {
  writeFile(conversationId: string, request: FileWriteRequest): Promise<ApiResult<FileWriteReply>>;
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
    getFileEdits: () => call("GET", EDITS_PATH, json(readFileEditsReply)),
    setFileEdits: (settings) => call("POST", EDITS_PATH, json(readFileEditsReply), settings),
  };
}
