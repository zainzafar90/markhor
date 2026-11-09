/* ported from T3 Code (MIT): apps/server/src/storageCleanup.ts */
import type { ScheduleTaskView } from "../../contract/schedule/schedule-task-contract.ts";

/* only a limit-recovery resume carries moved_on_seq */
export function heldChats(tasks: readonly ScheduleTaskView[]): Set<string> {
  const held = new Set<string>();

  for (const task of tasks) {
    const resumes = task.moved_on_seq !== null && task.schedule.kind === "once";

    if (task.enabled && resumes && task.target.kind === "chat") {
      held.add(task.target.conversation_id);
    }
  }

  return held;
}

/* a held chat counts as active now */
export function activityByChat(
  chats: readonly { conversation_id: string; last_activity_at: string }[],
  held: ReadonlySet<string>,
  now: number,
): Map<string, string> {
  const nowText = new Date(now).toISOString();

  return new Map(
    chats.map((chat) => [
      chat.conversation_id,
      held.has(chat.conversation_id) ? nowText : chat.last_activity_at,
    ]),
  );
}
