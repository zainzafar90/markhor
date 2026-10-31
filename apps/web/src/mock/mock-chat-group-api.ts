import type { ChatGroupApi } from "../chat-group/chat-group-api.ts";
import { createMockGroup } from "./mock-chat-group-create.ts";
import { keepMockGroupChat } from "./mock-chat-group-keep.ts";
import { groupStateOf, openGroups } from "./mock-chat-group-state.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, type RunAsync } from "./mock-reply.ts";

export function mockChatGroupApi(
  journal: MockJournal,
  read: RunAsync,
  write: RunAsync,
  drain: (conversation: MockConversation) => void,
): ChatGroupApi {
  const state = groupStateOf(journal);

  return {
    createChatGroup: (body) => write(() => createMockGroup(journal, state, body, drain)),
    listChatGroups: () => read(() => ok(200, openGroups(journal, state))),
    keepGroupChat: (groupId, body) => write(() => keepMockGroupChat(journal, groupId, body)),
  };
}
