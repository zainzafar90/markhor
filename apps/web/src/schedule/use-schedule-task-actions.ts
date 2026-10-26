import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ScheduleTaskView } from "../contract/schedule-task-contract.ts";
import { invalidateSchedule } from "./schedule-queries.ts";
import { useScheduleCommand, type ScheduleCommand } from "./use-schedule-command.ts";

export type ScheduleTaskActions = {
  command: ScheduleCommand;
  /* resolves true when the server accepted it */
  runNow(): Promise<boolean>;
  setEnabled(enabled: boolean): Promise<boolean>;
  remove(): Promise<boolean>;
};

export function useScheduleTaskActions(
  session: AppSession,
  task: ScheduleTaskView,
): ScheduleTaskActions {
  const client = useQueryClient();
  const command = useScheduleCommand(session);
  const envKey = session.environment.key;
  const { run } = command;
  const { task_id: taskId, version } = task;

  const settle = useCallback(
    async (ok: boolean): Promise<boolean> => {
      await invalidateSchedule(client, envKey);
      return ok;
    },
    [client, envKey],
  );

  const runNow = useCallback(
    async () => settle((await run(() => session.api.runScheduleTaskNow(taskId))).kind === "ok"),
    [run, settle, session, taskId],
  );

  const setEnabled = useCallback(
    async (enabled: boolean) =>
      settle(
        (
          await run(() =>
            session.api.setScheduleEnabled(taskId, { expected_version: version, enabled }),
          )
        ).kind === "ok",
      ),
    [run, settle, session, taskId, version],
  );

  const remove = useCallback(
    async () => settle((await run(() => session.api.deleteScheduleTask(taskId))).kind === "ok"),
    [run, settle, session, taskId],
  );

  return { command, runNow, setEnabled, remove };
}
