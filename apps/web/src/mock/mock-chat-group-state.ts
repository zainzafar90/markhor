import type {
  ChatGroupList,
  ChatGroupReply,
  ChatGroupView,
  DiscardedGroupChat,
  GroupMemberView,
} from "../contract/conversation/chat-group-contract.ts";
import type { CreateChatGroup } from "../contract/conversation/chat-group-request-contract.ts";
import type { MockJournal } from "./mock-journal.ts";

export type MockKept = { conversationId: string; archived: DiscardedGroupChat[] };

export type MockGroup = {
  request: CreateChatGroup;
  title: string;
  createdAt: string;
  members: GroupMemberView[];
  kept: MockKept | null;
};

export type MockGroupState = { groups: Map<string, MockGroup> };

const states = new WeakMap<MockJournal, MockGroupState>();

export function groupStateOf(journal: MockJournal): MockGroupState {
  const found = states.get(journal);

  if (found) {
    return found;
  }

  const fresh: MockGroupState = { groups: new Map() };

  states.set(journal, fresh);
  return fresh;
}

function viewOf(group: MockGroup): ChatGroupView {
  return {
    group_id: group.request.group_id,
    title: group.title,
    placement: group.request.placement,
    project_id: group.request.project_id,
    created_at: group.createdAt,
    members: [...group.members],
  };
}

export function groupReply(
  journal: MockJournal,
  group: MockGroup,
  replayed: boolean,
): ChatGroupReply {
  return { environment_id: journal.environmentId, replayed, group: viewOf(group) };
}

function isLive(journal: MockJournal, member: GroupMemberView): boolean {
  const chat = journal.conversations.get(member.conversation_id);

  return chat !== undefined && chat.archivedAt === null;
}

export function openGroups(journal: MockJournal, state: MockGroupState): ChatGroupList {
  const groups = [...state.groups.values()]
    .filter((group) => group.kept === null)
    .map((group) => ({
      ...group,
      members: group.members.filter(
        (member) => member.state === "failed" || isLive(journal, member),
      ),
    }))
    .filter((group) => group.members.filter((member) => isLive(journal, member)).length >= 2)
    .map(viewOf)
    .toReversed();

  return { environment_id: journal.environmentId, groups };
}
