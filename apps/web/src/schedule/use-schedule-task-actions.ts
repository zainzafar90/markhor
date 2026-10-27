import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import type { ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ScheduleTaskView } from "../contract/schedule-task-contract.ts";
import type { StorageLike } from "../send/send-record.ts";
import { invalidateSchedule } from "./schedule-queries.ts";
import { createRunOperations } from "./schedule-run-operation.ts";
import { useScheduleCommand, type ScheduleCommand } from "./use-schedule-command.ts";

function pageStorage(): StorageLike | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

const runOperations = createRunOperations(pageStorage());

/* without a kept id a lost reply could run the task twice */
const NOT_KEPT: ApiResult<never> = {
  kind: "unknown",
  reason:
    "This browser could not keep the run safe, so it was not started. Free some space and try again.",
};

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

  const runNow = useCallback(async () => {
    const operation = runOperations.begin(taskId);

    if (operation.kind === "unsaved") {
      return settle((await run(() => Promise.resolve(NOT_KEPT))).kind === "ok");
    }

    const outcome = await run(() => session.api.runScheduleTaskNow(taskId, operation.id));

    if (outcome.kind === "ok") {
      runOperations.settled(taskId, operation.id);
    }

    return settle(outcome.kind === "ok");
  }, [run, settle, session, taskId]);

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
