import { chatPath, json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readChatFindResults,
  type ChatFindResults,
} from "../contract/conversation/chat-find-contract.ts";
import {
  readTimelineTurns,
  readTurnPreview,
  type TimelineTurns,
  type TurnPreview,
} from "../contract/conversation/timeline-contract.ts";

export type FindApi = {
  findInChat(
    conversationId: string,
    q: string,
    signal?: AbortSignal,
  ): Promise<ApiResult<ChatFindResults>>;
  listTurns(conversationId: string, slots: number): Promise<ApiResult<TimelineTurns>>;
  turnPreview(conversationId: string, ordinal: number): Promise<ApiResult<TurnPreview>>;
};

export function createHttpFindApi(call: HttpCall): FindApi {
  return {
    findInChat: (conversationId, q, signal) =>
      call(
        "GET",
        `${chatPath(conversationId, "find")}?${new URLSearchParams({ q })}`,
        json(readChatFindResults),
        undefined,
        undefined,
        signal,
      ),
    listTurns: (conversationId, slots) =>
      call("GET", `${chatPath(conversationId, "turns")}?slots=${slots}`, json(readTimelineTurns)),
    turnPreview: (conversationId, ordinal) =>
      call("GET", chatPath(conversationId, `turns/${ordinal}/preview`), json(readTurnPreview)),
  };
}
