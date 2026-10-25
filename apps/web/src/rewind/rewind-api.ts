import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readRestoreDone,
  type RestoreDone,
  type RestoreSelection,
} from "../contract/checkpoint-contract.ts";
import {
  readRewindPreview,
  type RewindPreview,
  type RewindRequest,
} from "../contract/rewind-contract.ts";
import {
  readForkReply,
  readRewindReply,
  readRewindStateReply,
  readRewindUndone,
  type ForkReply,
  type ForkRequest,
  type RewindReply,
  type RewindStateReply,
  type RewindUndone,
} from "../contract/rewind-reply-contract.ts";

export type RewindApi = {
  previewRewind(conversationId: string, blockId: string): Promise<ApiResult<RewindPreview>>;
  rewind(conversationId: string, body: RewindRequest): Promise<ApiResult<RewindReply>>;
  getRewindState(conversationId: string): Promise<ApiResult<RewindStateReply>>;
  undoRewind(conversationId: string, rewindId: string): Promise<ApiResult<RewindUndone>>;
  forkChat(conversationId: string, body: ForkRequest): Promise<ApiResult<ForkReply>>;
  /* files only: the chat stays as it is */
  restoreFiles(
    conversationId: string,
    body: { request_id: string; run_id: string; paths: RestoreSelection[] },
  ): Promise<ApiResult<RestoreDone>>;
};

function path(conversationId: string, tail: string): string {
  return `/v1/conversations/${encodeURIComponent(conversationId)}/${tail}`;
}

export function createHttpRewindApi(call: HttpCall): RewindApi {
  return {
    previewRewind: (conversationId, blockId) =>
      call("POST", path(conversationId, "rewind-preview"), json(readRewindPreview), {
        block_id: blockId,
      }),
    rewind: (conversationId, body) =>
      call("POST", path(conversationId, "rewind"), json(readRewindReply), body),
    getRewindState: (conversationId) =>
      call("GET", path(conversationId, "rewind"), json(readRewindStateReply)),
    undoRewind: (conversationId, rewindId) =>
      call(
        "POST",
        path(conversationId, `rewind/${encodeURIComponent(rewindId)}/undo`),
        json(readRewindUndone),
        {},
      ),
    forkChat: (conversationId, body) =>
      call("POST", path(conversationId, "fork"), json(readForkReply), body),
    restoreFiles: (conversationId, body) =>
      call("POST", path(conversationId, "restore"), json(readRestoreDone), body),
  };
}
