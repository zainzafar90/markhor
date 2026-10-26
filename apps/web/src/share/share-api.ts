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

/* a read is a GET: it never spends the write limit */
export function shareQuery(request: ShareRequest): string {
  const params = new URLSearchParams({ format: request.format });

  if (request.from_ordinal !== undefined) {
    params.set("from_ordinal", String(request.from_ordinal));
  }

  if (request.to_ordinal !== undefined) {
    params.set("to_ordinal", String(request.to_ordinal));
  }

  for (const [key, value] of Object.entries(request.include)) {
    params.set(key, String(value));
  }

  params.set("utc_offset_minutes", String(request.utc_offset_minutes));
  params.set("preview", String(request.preview));

  return params.toString();
}

export function createHttpShareApi(call: HttpCall): ShareApi {
  return {
    exportChat: (conversationId, request, signal) =>
      call(
        "GET",
        `${chatPath(conversationId, "share")}?${shareQuery(request)}`,
        json(readShareExport),
        undefined,
        EXPORT_TIMEOUT_MS,
        signal,
      ),
  };
}
