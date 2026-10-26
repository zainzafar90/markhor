import type { ApiResult } from "../api/zenro-api.ts";
import type { ChatGroupApi } from "../fan-out/fan-out-api.ts";
import { createMockGroup } from "./mock-chat-group-create.ts";
import { keepMockGroupChat } from "./mock-chat-group-keep.ts";
import { groupStateOf, openGroups } from "./mock-chat-group-state.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T> | Promise<ApiResult<T>>) => Promise<ApiResult<T>>;

export function mockChatGroupApi(
  journal: MockJournal,
  read: Run,
  write: Run,
  drain: (conversation: MockConversation) => void,
): ChatGroupApi {
  const state = groupStateOf(journal);

  return {
    createChatGroup: (body) => write(() => createMockGroup(journal, state, body, drain)),
    listChatGroups: () => read(() => ok(200, openGroups(journal, state))),
    keepGroupChat: (groupId, body) => write(() => keepMockGroupChat(journal, groupId, body)),
  };
}
