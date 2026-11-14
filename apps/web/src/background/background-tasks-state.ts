import type {
  BackgroundTask,
  BackgroundTasksUpdate,
} from "../contract/background/background-tasks-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

type Background = Pick<ConversationSummary, "background_tasks" | "background_task_count">;

export type BackgroundTasks = { tasks: readonly BackgroundTask[]; total: number };

const NONE: BackgroundTasks = { tasks: [], total: 0 };

/* absent reads as empty; older servers omit both */
export function backgroundOf(summary: Background | null | undefined): BackgroundTasks {
  const tasks = summary?.background_tasks ?? [];
  const total = Math.max(summary?.background_task_count ?? 0, tasks.length);

  return total === 0 ? NONE : { tasks, total };
}

export function hasBackgroundTasks(summary: Background | null | undefined): boolean {
  return backgroundOf(summary).total > 0;
}

export function runningTasksLabel(total: number): string {
  return total === 1 ? "1 running task" : `${total} running tasks`;
}

export function unlistedCount(background: BackgroundTasks): number {
  return Math.max(0, background.total - background.tasks.length);
}

export function unlistedLine(count: number): string {
  return count === 1 ? "1 more not listed" : `${count} more not listed`;
}

function withoutBackground(chat: ConversationSummary): ConversationSummary {
  const rest = { ...chat };

  delete rest.background_tasks;
  delete rest.background_task_count;

  return rest;
}

export function withUpdate(
  chat: ConversationSummary,
  update: BackgroundTasksUpdate,
): ConversationSummary {
  const next =
    update.total === 0 && update.tasks.length === 0
      ? withoutBackground(chat)
      : {
          ...chat,
          background_tasks: update.tasks,
          background_task_count: update.total,
        };

  /* awake: no run, yet working */
  return update.awake && next.status === "idle" ? { ...next, status: "running" } : next;
}

export function leavesAwake(chat: ConversationSummary, update: BackgroundTasksUpdate): boolean {
  return !update.awake && chat.status === "running";
}

export function applyUpdate(
  chats: readonly ConversationSummary[],
  update: BackgroundTasksUpdate,
): readonly ConversationSummary[] {
  if (!chats.some((chat) => chat.conversation_id === update.conversation_id)) {
    return chats;
  }

  return chats.map((chat) =>
    chat.conversation_id === update.conversation_id ? withUpdate(chat, update) : chat,
  );
}
