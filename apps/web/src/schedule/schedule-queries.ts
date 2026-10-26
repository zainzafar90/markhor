import type { QueryClient, UseQueryOptions } from "@tanstack/react-query";

import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ScheduleRunList } from "../contract/schedule-run-contract.ts";
import type { ResumeOfferReply, ScheduleTaskList } from "../contract/schedule-task-contract.ts";
import { chatKey, familyKey } from "../environments/env-query-keys.ts";
import { RUN_HISTORY_LIMIT } from "./schedule-api.ts";

export const SCHEDULE_REFRESH_MS = 15_000;

const HEADER_STALE_MS = 60_000;

async function value<T>(session: AppSession, call: Promise<ApiResult<T>>): Promise<T> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function scheduleListKey(envKey: string): readonly unknown[] {
  return [...familyKey(envKey, "schedule"), "tasks"];
}

export function scheduleRunsKey(envKey: string, taskId: string): readonly unknown[] {
  return [...familyKey(envKey, "schedule"), "runs", taskId];
}

export const resumeOfferKey = chatKey("schedule-resume");

export function resumeAttemptKey(envKey: string, runId: string): readonly unknown[] {
  return [...familyKey(envKey, "schedule-resume-attempt"), runId];
}

export type ListWatch = "open" | "passive";

export function listRefetchMs(watch: ListWatch): number | false {
  return watch === "open" ? SCHEDULE_REFRESH_MS : false;
}

export function scheduleListQuery(
  session: AppSession,
  watch: ListWatch,
): UseQueryOptions<ScheduleTaskList> {
  return {
    queryKey: scheduleListKey(session.environment.key),
    queryFn: () => value(session, session.api.listScheduleTasks()),
    refetchInterval: listRefetchMs(watch),
    staleTime: watch === "open" ? 0 : HEADER_STALE_MS,
  };
}

export function scheduleRunsQuery(
  session: AppSession,
  taskId: string,
): UseQueryOptions<ScheduleRunList> {
  return {
    queryKey: scheduleRunsKey(session.environment.key, taskId),
    queryFn: () => value(session, session.api.listScheduleRuns(taskId, RUN_HISTORY_LIMIT)),
  };
}

export function resumeOfferQuery(
  session: AppSession,
  conversationId: string,
): UseQueryOptions<ResumeOfferReply> {
  return {
    queryKey: resumeOfferKey(session.environment.key, conversationId),
    queryFn: () => value(session, session.api.getResumeOffer(conversationId)),
    staleTime: HEADER_STALE_MS,
  };
}

export function invalidateSchedule(client: QueryClient, envKey: string): Promise<void> {
  return client.invalidateQueries({ queryKey: familyKey(envKey, "schedule") });
}
