import type { QueryClient, QueryFunctionContext } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import type { PrChecks } from "../contract/pull-request-checks-contract.ts";
import type { PrDetail, PrPatchReply } from "../contract/pull-request-detail-contract.ts";
import type { PrSection } from "../contract/pull-request-facts-contract.ts";
import type { PrList } from "../contract/pull-request-list-contract.ts";
import { prChecksKey, prDetailKey, prListKey, prPatchKey } from "../environments/env-query-keys.ts";
import { refused, type Failed } from "../git/turn-load.ts";
import { retryFailedPatches } from "./pr-patch-retry.ts";
import { checksPollMs } from "./pr-poll.ts";

export type PrSession = Pick<AppSession, "api" | "environment" | "reportUnauthorized">;

export type PrDetailLoad = { kind: "ok"; detail: PrDetail } | Failed<PrDetail>;
export type PrChecksLoad =
  | { kind: "ok"; checks: PrSection<PrChecks> }
  | Failed<PrSection<PrChecks>>;
export type PrListLoad = { kind: "ok"; list: PrList } | Failed<PrList>;
export type PrPatchLoad = { kind: "ok"; patch: PrPatchReply } | Failed<PrPatchReply>;

const DETAIL_STALE_MS = 30_000;

const FIRST_PAGE: string | null = null;

export async function loadDetail(
  session: PrSession,
  projectId: string,
  number: number,
  refresh: boolean,
): Promise<PrDetailLoad> {
  const result = await session.api.getPrDetail(projectId, number, refresh);

  return result.kind === "ok" ? { kind: "ok", detail: result.value } : refused(session, result);
}

export async function loadChecks(
  session: PrSession,
  projectId: string,
  number: number,
  refresh: boolean,
): Promise<PrChecksLoad> {
  const result = await session.api.getPrChecks(projectId, number, refresh);

  return result.kind === "ok" ? { kind: "ok", checks: result.value } : refused(session, result);
}

type ReadOptions<T> = {
  queryKey: readonly unknown[];
  staleTime: number;
  queryFn: (context: QueryFunctionContext) => Promise<T>;
};

export function prDetailQuery(
  session: PrSession,
  projectId: string,
  number: number,
): ReadOptions<PrDetailLoad> {
  return {
    queryKey: prDetailKey(session.environment.key, projectId, number),
    staleTime: DETAIL_STALE_MS,
    queryFn: () => loadDetail(session, projectId, number, false),
  };
}

export function prChecksQuery(
  session: PrSession,
  projectId: string,
  number: number,
): ReadOptions<PrChecksLoad> & {
  refetchIntervalInBackground: boolean;
  refetchInterval: (query: { state: { data: PrChecksLoad | undefined } }) => number;
} {
  return {
    queryKey: prChecksKey(session.environment.key, projectId, number),
    staleTime: DETAIL_STALE_MS,
    refetchIntervalInBackground: false,
    refetchInterval: (query: { state: { data: PrChecksLoad | undefined } }): number => {
      const data = query.state.data;
      const ready =
        data?.kind === "ok" && data.checks.state === "ready" ? data.checks.data : undefined;

      return checksPollMs(ready);
    },
    queryFn: () => loadChecks(session, projectId, number, false),
  };
}

export function prListQuery(
  session: PrSession,
  projectId: string,
): Omit<ReadOptions<PrListLoad>, "queryFn"> & {
  queryFn: (
    context: QueryFunctionContext<readonly unknown[], string | null>,
  ) => Promise<PrListLoad>;
  initialPageParam: string | null;
  getNextPageParam: (last: PrListLoad) => string | null | undefined;
} {
  return {
    queryKey: prListKey(session.environment.key, projectId),
    staleTime: DETAIL_STALE_MS,
    initialPageParam: FIRST_PAGE,
    queryFn: async (
      context: QueryFunctionContext<readonly unknown[], string | null>,
    ): Promise<PrListLoad> => {
      const result = await session.api.getPrList(projectId, context.pageParam, false);

      return result.kind === "ok" ? { kind: "ok", list: result.value } : refused(session, result);
    },
    getNextPageParam: (last: PrListLoad): string | null | undefined =>
      last.kind === "ok" ? (last.list.next_cursor ?? undefined) : undefined,
  };
}

export function prPatchQuery(
  session: PrSession,
  projectId: string,
  number: number,
  head: string,
  path: string,
): ReadOptions<PrPatchLoad> {
  return {
    queryKey: prPatchKey(session.environment.key, projectId, number, head, path),
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: async ({ signal }: QueryFunctionContext): Promise<PrPatchLoad> => {
      const result = await session.api.getPrPatch(projectId, number, { path, head }, signal);

      return result.kind === "ok" ? { kind: "ok", patch: result.value } : refused(session, result);
    },
  };
}

export async function refreshDetail(
  session: PrSession,
  client: QueryClient,
  projectId: string,
  number: number,
): Promise<PrDetailLoad> {
  const key = session.environment.key;
  const load = await loadDetail(session, projectId, number, true);

  client.setQueryData(prDetailKey(key, projectId, number), load);
  await retryFailedPatches(client, key, projectId, number);

  if (load.kind === "ok") {
    client.setQueryData(prChecksKey(key, projectId, number), {
      kind: "ok",
      checks: load.detail.checks,
    } satisfies PrChecksLoad);
  }

  return load;
}

export async function refreshList(
  session: PrSession,
  client: QueryClient,
  projectId: string,
): Promise<void> {
  const result = await session.api.getPrList(projectId, null, true);
  const load: PrListLoad =
    result.kind === "ok" ? { kind: "ok", list: result.value } : refused(session, result);

  client.setQueryData(prListKey(session.environment.key, projectId), {
    pages: [load],
    pageParams: [null],
  });
}
