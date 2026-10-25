import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { readChatFindResults, type ChatFindResults } from "../contract/chat-find-contract.ts";
import {
  readTimelineTurns,
  readTurnPreview,
  type TimelineTurns,
  type TurnPreview,
} from "../contract/timeline-contract.ts";

export type FindApi = {
  findInChat(
    conversationId: string,
    q: string,
    signal?: AbortSignal,
  ): Promise<ApiResult<ChatFindResults>>;
  listTurns(conversationId: string, slots: number): Promise<ApiResult<TimelineTurns>>;
  turnPreview(conversationId: string, ordinal: number): Promise<ApiResult<TurnPreview>>;
};

function chat(conversationId: string, action: string): string {
  return `/v1/conversations/${encodeURIComponent(conversationId)}/${action}`;
}

export function createHttpFindApi(call: HttpCall): FindApi {
  return {
    findInChat: (conversationId, q, signal) =>
      call(
        "GET",
        `${chat(conversationId, "find")}?${new URLSearchParams({ q })}`,
        json(readChatFindResults),
        undefined,
        undefined,
        signal,
      ),
    listTurns: (conversationId, slots) =>
      call("GET", `${chat(conversationId, "turns")}?slots=${slots}`, json(readTimelineTurns)),
    turnPreview: (conversationId, ordinal) =>
      call("GET", chat(conversationId, `turns/${ordinal}/preview`), json(readTurnPreview)),
  };
}
