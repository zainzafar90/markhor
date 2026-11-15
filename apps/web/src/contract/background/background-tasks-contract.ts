import { readExact, readUuid, type Reader } from "../contract-reader.ts";
import { readOneOfOr } from "../contract-reader-fallback.ts";

const TASK_KINDS = ["command", "agent"] as const;

export type BackgroundTaskKind = (typeof TASK_KINDS)[number];

export type BackgroundTask = { id: string; kind: BackgroundTaskKind; description: string };

/* tasks: at most 20; total: the full count */
export type BackgroundTasksUpdate = {
  conversation_id: string;
  awake: boolean;
  tasks: BackgroundTask[];
  total: number;
};

/* absent on summaries when empty */
export type SummaryBackground = {
  background_tasks?: BackgroundTask[];
  background_task_count?: number;
  /* epoch ms the agent's own wake-up is due */
  wakeup_at?: number;
  /* a live worktree has a pull request */
  open_pr?: boolean;
};

function readTask(value: unknown, path: string): BackgroundTask {
  const task = readExact(value, path, ["id", "kind", "description"]);

  return {
    id: task.str("id"),
    /* a newer kind reads as a command */
    kind: readOneOfOr(task, "kind", TASK_KINDS, "command"),
    description: task.str("description"),
  };
}

function readTasks(reader: Reader, key: string): BackgroundTask[] {
  return reader.list(key).map((item, index) => readTask(item, `${reader.path}.${key}[${index}]`));
}

export function readSummaryBackground(summary: Reader): SummaryBackground {
  const count = summary.raw("background_task_count");

  return {
    ...(summary.raw("open_pr") === undefined ? {} : { open_pr: summary.bool("open_pr") }),
    ...(summary.raw("wakeup_at") === undefined ? {} : { wakeup_at: summary.uint("wakeup_at") }),
    ...(summary.raw("background_tasks") === undefined
      ? {}
      : { background_tasks: readTasks(summary, "background_tasks") }),
    ...(count === undefined
      ? {}
      : { background_task_count: summary.uint("background_task_count") }),
  };
}

export function readBackgroundTasksUpdate(value: unknown): BackgroundTasksUpdate {
  const update = readExact(value, "conversation.background_tasks", [
    "conversation_id",
    "awake",
    "tasks",
    "total",
  ]);

  return {
    conversation_id: readUuid(update, "conversation_id"),
    awake: update.bool("awake"),
    tasks: readTasks(update, "tasks"),
    total: update.uint("total"),
  };
}

/* one switch per agent; all three are sent */
export type BackgroundTasksSettings = { claude: boolean; codex: boolean; opencode: boolean };

export type BackgroundTasksReply = BackgroundTasksSettings & { environment_id: string };

export function readBackgroundTasksSettings(value: unknown): BackgroundTasksSettings {
  const settings = readExact(value, "background_tasks", ["claude", "codex", "opencode"]);

  return {
    claude: settings.bool("claude"),
    codex: settings.bool("codex"),
    opencode: settings.bool("opencode"),
  };
}

export function readBackgroundTasksReply(value: unknown): BackgroundTasksReply {
  const reply = readExact(value, "background_tasks", [
    "environment_id",
    "claude",
    "codex",
    "opencode",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    claude: reply.bool("claude"),
    codex: reply.bool("codex"),
    opencode: reply.bool("opencode"),
  };
}
