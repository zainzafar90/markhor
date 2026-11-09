import { chatPath, json, queryString, type BlobCall, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readShareExport,
  type ShareExport,
  type ShareRequest,
} from "../contract/transfer/share-contract.ts";

const EXPORT_TIMEOUT_MS = 40_000;

export type ShareApi = {
  exportChat(
    conversationId: string,
    request: ShareRequest,
    signal?: AbortSignal,
  ): Promise<ApiResult<ShareExport>>;
  /* nth image of the range */
  shareImage(
    conversationId: string,
    index: number,
    range: Pick<ShareRequest, "from_ordinal" | "to_ordinal">,
  ): Promise<ApiResult<Blob>>;
};

/* a GET: never spends the write limit */
export function shareQuery(request: ShareRequest): string {
  const { from_ordinal: from, to_ordinal: to } = request;
  const include = Object.fromEntries(
    Object.entries(request.include).map(([key, value]) => [key, String(value)]),
  );

  return queryString({
    format: request.format,
    from_ordinal: from === undefined ? null : String(from),
    to_ordinal: to === undefined ? null : String(to),
    ...include,
    utc_offset_minutes: String(request.utc_offset_minutes),
    preview: String(request.preview),
  });
}

export function createHttpShareApi(call: HttpCall, blob: BlobCall): ShareApi {
  return {
    exportChat: (conversationId, request, signal) =>
      call(
        "GET",
        `${chatPath(conversationId, "share")}${shareQuery(request)}`,
        json(readShareExport),
        undefined,
        EXPORT_TIMEOUT_MS,
        signal,
      ),
    shareImage: (conversationId, index, range) => {
      const { from_ordinal: from, to_ordinal: to } = range;
      const query = queryString({
        from_ordinal: from === undefined ? null : String(from),
        to_ordinal: to === undefined ? null : String(to),
      });

      return blob(chatPath(conversationId, `share/images/${index}${query}`));
    },
  };
}
