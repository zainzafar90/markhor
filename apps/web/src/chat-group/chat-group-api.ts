import type { HttpCall } from "../api/http-call.ts";
import { json } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readChatGroupList,
  readChatGroupReply,
  readKeepGroupReply,
  type ChatGroupList,
  type ChatGroupReply,
  type KeepGroupReply,
} from "../contract/conversation/chat-group-contract.ts";
import type {
  CreateChatGroup,
  KeepGroupChat,
} from "../contract/conversation/chat-group-request-contract.ts";

export type ChatGroupApi = {
  createChatGroup(body: CreateChatGroup): Promise<ApiResult<ChatGroupReply>>;
  listChatGroups(): Promise<ApiResult<ChatGroupList>>;
  keepGroupChat(groupId: string, body: KeepGroupChat): Promise<ApiResult<KeepGroupReply>>;
};

export function createHttpChatGroupApi(call: HttpCall): ChatGroupApi {
  return {
    createChatGroup: (body) => call("POST", "/v1/chat-groups", json(readChatGroupReply), body),
    listChatGroups: () => call("GET", "/v1/chat-groups", json(readChatGroupList)),
    keepGroupChat: (groupId, body) =>
      call(
        "POST",
        `/v1/chat-groups/${encodeURIComponent(groupId)}/keep`,
        json(readKeepGroupReply),
        body,
      ),
  };
}
