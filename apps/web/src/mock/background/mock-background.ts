import type { ApiResult } from "../../api/api-result.ts";
import type {
  BackgroundTask,
  BackgroundTasksReply,
  BackgroundTasksSettings,
  BackgroundTasksUpdate,
  SummaryBackground,
} from "../../contract/conversation/background-tasks-contract.ts";
import type { BackgroundTasksApi } from "../../background/background-tasks-api.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, type Run } from "../mock-reply.ts";

/* the server lists at most 20 */
const LISTED = 20;

export function mockSummaryBackground(conversation: MockConversation): SummaryBackground {
  const tasks = conversation.background?.tasks ?? [];

  if (tasks.length === 0) {
    return {};
  }

  return { background_tasks: tasks.slice(0, LISTED), background_task_count: tasks.length };
}

/* sets the chat's tasks and sends the live update */
export function setMockBackground(
  journal: MockJournal,
  conversation: MockConversation,
  tasks: readonly BackgroundTask[],
  awake: boolean,
): void {
  conversation.background = { tasks: [...tasks], awake };

  const update: BackgroundTasksUpdate = {
    conversation_id: conversation.id,
    awake,
    tasks: tasks.slice(0, LISTED),
    total: tasks.length,
  };

  journal.background.forEach((listener) => listener(update));
}

export function mockBackgroundApi(journal: MockJournal, read: Run, write: Run): BackgroundTasksApi {
  let settings: BackgroundTasksSettings = { claude: true, codex: true, opencode: true };

  const reply = (): ApiResult<BackgroundTasksReply> =>
    ok(200, { environment_id: journal.environmentId, ...settings });

  return {
    getBackgroundTasks: () => read(reply),
    setBackgroundTasks: (next) =>
      write(() => {
        settings = { claude: next.claude, codex: next.codex, opencode: next.opencode };

        return reply();
      }),
  };
}
