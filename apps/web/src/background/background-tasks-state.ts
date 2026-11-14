import type {
  BackgroundTask,
  BackgroundTasksUpdate,
} from "../contract/background/background-tasks-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

type Background = Pick<
  ConversationSummary,
  "background_tasks" | "background_task_count" | "wakeup_at"
>;

/* the agent's own wake-up, listed after its tasks */
export const WAKEUP_TASK_ID = "scheduled-wakeup";

const MINUTE = 60_000;

export type BackgroundTasks = { tasks: readonly BackgroundTask[]; total: number };

const NONE: BackgroundTasks = { tasks: [], total: 0 };

/* absent reads as empty; older servers omit both */
export function backgroundOf(summary: Background | null | undefined): BackgroundTasks {
  const tasks = summary?.background_tasks ?? [];
  const total = Math.max(summary?.background_task_count ?? 0, tasks.length);

  return total === 0 ? NONE : { tasks, total };
}

/* tasks that run now: a wake-up only waits */
export function runningOf(background: BackgroundTasks): BackgroundTasks {
  const tasks = background.tasks.filter((task) => task.id !== WAKEUP_TASK_ID);

  return { tasks, total: Math.max(0, background.total - (background.tasks.length - tasks.length)) };
}

export function hasBackgroundTasks(summary: Background | null | undefined): boolean {
  return runningOf(backgroundOf(summary)).total > 0;
}

export function runningTasksLabel(total: number): string {
  return total === 1 ? "1 running task" : `${total} running tasks`;
}

/* null: none pending */
export function wakeupAtOf(summary: Background | null | undefined): number | null {
  return summary?.wakeup_at ?? null;
}

export function wakesInLabel(due: number, now: number): string {
  const minutes = Math.ceil((due - now) / MINUTE);

  if (minutes <= 0) {
    return "Waking now";
  }

  if (minutes < 60) {
    return `Wakes in ${minutes} min`;
  }

  const [hours, rest] = [Math.floor(minutes / 60), minutes % 60];

  return rest === 0 ? `Wakes in ${hours} h` : `Wakes in ${hours} h ${rest} min`;
}

/* running tasks and the wake-up, on one line */
export function backgroundLineLabel(running: number, wakeup: string | null): string | null {
  const parts = [running > 0 ? runningTasksLabel(running) : null, wakeup].filter(
    (part) => part !== null,
  );

  return parts.length === 0 ? null : parts.join(" · ");
}

export function unlistedCount(background: BackgroundTasks): number {
  return Math.max(0, background.total - background.tasks.length);
}

export function unlistedLine(count: number): string {
  return count === 1 ? "1 more not listed" : `${count} more not listed`;
}

function withoutWakeup(chat: ConversationSummary): ConversationSummary {
  const rest = { ...chat };

  delete rest.wakeup_at;

  return rest;
}

function withoutBackground(chat: ConversationSummary): ConversationSummary {
  const rest = withoutWakeup(chat);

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
          ...(listsWakeup(update) ? chat : withoutWakeup(chat)),
          background_tasks: update.tasks,
          background_task_count: update.total,
        };

  /* awake: no run, yet working */
  return update.awake && next.status === "idle" ? { ...next, status: "running" } : next;
}

/* its time rides the list, not updates */
export function listsWakeup(update: BackgroundTasksUpdate): boolean {
  return update.tasks.some((task) => task.id === WAKEUP_TASK_ID);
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
