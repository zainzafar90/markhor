import {
  readBackgroundTasksReply,
  readBackgroundTasksSettings,
  readBackgroundTasksUpdate,
} from "./background-tasks-contract.ts";

export const BACKGROUND_READERS: Record<string, (value: unknown) => unknown> = {
  "background-tasks-update.json": readBackgroundTasksUpdate,
  "background-tasks-update-wakeup.json": readBackgroundTasksUpdate,
  "reply-background-tasks.json": readBackgroundTasksReply,
  "settings-background-tasks.json": readBackgroundTasksSettings,
};
