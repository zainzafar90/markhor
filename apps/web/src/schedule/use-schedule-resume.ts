import { skipToken, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { offerFor, resumeView, type ResumeView } from "./schedule-resume-model.ts";
import {
  invalidateSchedule,
  resumeAttemptKey,
  resumeOfferKey,
  resumeOfferQuery,
} from "./schedule-queries.ts";
import { useScheduleCommand } from "./use-schedule-command.ts";

type ResumeAttempt = { taskId: string; task: ScheduleTaskView | null };

export type ScheduleResume = {
  view: ResumeView;
  resume(): void;
  cancel(): void;
};

function forget(client: QueryClient, envKey: string, conversationId: string, runId: string) {
  client.removeQueries({ queryKey: resumeAttemptKey(envKey, runId) });

  return client.invalidateQueries({ queryKey: resumeOfferKey(envKey, conversationId) });
}

export function useScheduleResume(conversationId: string, runId: string): ScheduleResume {
  const session = useAppSession();
  const client = useQueryClient();
  const command = useScheduleCommand(session);
  const envKey = session.environment.key;
  const attemptKey = resumeAttemptKey(envKey, runId);
  const offerQuery = useQuery(resumeOfferQuery(session, conversationId));
  const attempt = useQuery<ResumeAttempt>({ queryKey: attemptKey, queryFn: skipToken });
  const offer = offerQuery.data ? offerFor(offerQuery.data, runId) : null;
  const { run, state } = command;

  const resume = useCallback((): void => {
    const taskId = attempt.data?.taskId ?? uuidV7();

    client.setQueryData<ResumeAttempt>(attemptKey, { taskId, task: null });
    void run(() =>
      session.api.resumeAtReset(conversationId, { task_id: taskId, run_id: runId }),
    ).then(async (outcome) => {
      if (outcome.kind === "ok") {
        client.setQueryData<ResumeAttempt>(attemptKey, { taskId, task: outcome.value.task });
        await invalidateSchedule(client, envKey);
      }

      if (outcome.kind === "stale") {
        await forget(client, envKey, conversationId, runId);
      }
    });
  }, [attempt.data, client, attemptKey, run, session, conversationId, runId, envKey]);

  const cancel = useCallback((): void => {
    const task = attempt.data?.task;

    if (!task) {
      return;
    }

    void run(() => session.api.deleteScheduleTask(task.task_id)).then(async (outcome) => {
      if (outcome.kind === "ok") {
        await invalidateSchedule(client, envKey);
        await forget(client, envKey, conversationId, runId);
      }
    });
  }, [attempt.data, run, session, client, envKey, conversationId, runId]);

  const task = attempt.data?.task ?? null;

  return { view: resumeView({ offer, task, command: state }), resume, cancel };
}
