import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readShareExport,
  type ShareExport,
  type ShareRequest,
} from "../contract/share-contract.ts";

/* a long chat reads and redacts for a while */
const EXPORT_TIMEOUT_MS = 40_000;

export type ShareApi = {
  exportChat(
    conversationId: string,
    request: ShareRequest,
    signal?: AbortSignal,
  ): Promise<ApiResult<ShareExport>>;
};

export function createHttpShareApi(call: HttpCall): ShareApi {
  return {
    exportChat: (conversationId, request, signal) =>
      call(
        "POST",
        chatPath(conversationId, "share"),
        json(readShareExport),
        request,
        EXPORT_TIMEOUT_MS,
        signal,
      ),
  };
}
