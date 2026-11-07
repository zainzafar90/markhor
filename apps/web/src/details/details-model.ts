import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { TodoStatus } from "../contract/run/todo-contract.ts";
import { isUnread } from "../conversations/chat-marks.ts";
import type { ChatStatus } from "../status/chat-status.ts";
import { chatStatus } from "../status/chat-status.ts";

/* chats this chat's agent started, newest first */
export function agentChildren(
  chats: readonly ConversationSummary[],
  parentId: string,
): ConversationSummary[] {
  return chats
    .filter((chat) => chat.started_by === parentId)
    .toSorted((left, right) => right.last_activity_at.localeCompare(left.last_activity_at));
}

export function childStatus(chat: ConversationSummary): ChatStatus {
  return chatStatus({
    status: chat.status,
    attention: chat.attention,
    unread: isUnread(chat),
    outcome: chat.last_run_outcome?.status ?? null,
  });
}

const TODO_STATUS: Record<TodoStatus, ChatStatus> = {
  pending: "queued",
  in_progress: "working",
  completed: "done",
};

export function todoRingStatus(status: TodoStatus): ChatStatus {
  return TODO_STATUS[status];
}
