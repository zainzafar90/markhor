import type { ApiResult } from "../api/markhor-api.ts";
import type {
  DiscardedGroupChat,
  KeepGroupReply,
} from "../contract/conversation/chat-group-contract.ts";
import type { KeepGroupChat } from "../contract/conversation/chat-group-request-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { groupStateOf, type MockGroup } from "./mock-chat-group-state.ts";
import { ok, rejection } from "./mock-reply.ts";
import { archiveMock } from "./workspace/mock-archive.ts";

function reply(
  journal: MockJournal,
  group: MockGroup,
  kept: string,
  archived: DiscardedGroupChat[],
  replayed: boolean,
): ApiResult<KeepGroupReply> {
  return ok(200, {
    environment_id: journal.environmentId,
    replayed,
    group_id: group.request.group_id,
    kept,
    archived,
  });
}

function archiveOthers(journal: MockJournal, group: MockGroup, kept: string): DiscardedGroupChat[] {
  return group.members
    .filter((member) => member.conversation_id !== kept)
    .flatMap((member) => {
      const chat = journal.conversations.get(member.conversation_id);

      if (!chat) {
        return [];
      }

      archiveMock(journal, chat.id, { remove_worktree: false });

      return [{ conversation_id: chat.id, worktree_id: chat.worktreeId }];
    });
}

export function keepMockGroupChat(
  journal: MockJournal,
  groupId: string,
  body: KeepGroupChat,
): ApiResult<KeepGroupReply> {
  const group = groupStateOf(journal).groups.get(groupId);

  if (!group) {
    return rejection(journal, "not_found", "unknown group");
  }

  if (group.kept !== null) {
    return group.kept.conversationId === body.conversation_id
      ? reply(journal, group, group.kept.conversationId, group.kept.archived, true)
      : rejection(journal, "invalid", "this group already kept another chat");
  }

  const member = group.members.find((each) => each.conversation_id === body.conversation_id);

  if (!member || !journal.conversations.has(member.conversation_id)) {
    return rejection(journal, "invalid", "that chat is not in this group");
  }

  const archived = archiveOthers(journal, group, body.conversation_id);

  group.kept = { conversationId: body.conversation_id, archived };

  return reply(journal, group, body.conversation_id, archived, false);
}
