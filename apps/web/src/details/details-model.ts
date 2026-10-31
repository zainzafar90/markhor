import type { DiffFile } from "../contract/git/git-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { TodoStatus } from "../contract/run/todo-contract.ts";
import { isUnread } from "../conversations/chat-marks.ts";
import type { ChatStatus } from "../status/chat-status.ts";
import { chatStatus } from "../status/chat-status.ts";

export const CHANGES_SHOWN = 2;

function changeSize(file: DiffFile): number {
  return (file.additions ?? 0) + (file.deletions ?? 0);
}

/* the top files by size, then a count of the rest */
export function topChanges(files: readonly DiffFile[]): { shown: DiffFile[]; more: number } {
  const shown = files
    .toSorted((left, right) => changeSize(right) - changeSize(left))
    .slice(0, CHANGES_SHOWN);

  return { shown, more: files.length - shown.length };
}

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

/* the file's folder is faint, its name is not */
export function splitPath(path: string): { dir: string; name: string } {
  const cut = path.lastIndexOf("/");

  return cut === -1
    ? { dir: "", name: path }
    : { dir: path.slice(0, cut + 1), name: path.slice(cut + 1) };
}
