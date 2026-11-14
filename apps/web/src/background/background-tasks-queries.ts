import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { BackgroundTasksReply } from "../contract/conversation/background-tasks-contract.ts";
import { backgroundTasksKey } from "../environments/env-query-keys.ts";

export function backgroundTasksQuery(session: AppSession) {
  return {
    queryKey: backgroundTasksKey(session.environment.key),
    queryFn: (): Promise<BackgroundTasksReply> =>
      apiValue(session, session.api.getBackgroundTasks()),
  };
}
