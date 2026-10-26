import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { PrChecks } from "../contract/pull-request-checks-contract.ts";
import type { PrDetail } from "../contract/pull-request-detail-contract.ts";
import type { PrSection } from "../contract/pull-request-facts-contract.ts";
import { prChecksKey } from "../environments/env-query-keys.ts";
import { seenHeadMoved } from "./pr-poll.ts";
import {
  prChecksQuery,
  prDetailQuery,
  refreshDetail,
  type PrChecksLoad,
  type PrDetailLoad,
} from "./pr-queries.ts";

export type PrDetailState = {
  load: PrDetailLoad | undefined;
  detail: PrDetail | null;
  checks: PrSection<PrChecks> | null;
  bound: string | null;
  moved: boolean;
  refreshing: boolean;
  readAt: number;
  refresh(): void;
  reload(): void;
};

export function usePrDetail(
  projectId: string,
  number: number,
  initialHead: string | null,
  onRebound?: () => void,
): PrDetailState {
  const session = useAppSession();
  const client = useQueryClient();
  const query = useQuery(prDetailQuery(session, projectId, number));
  const [bound, setBound] = useState(initialHead);
  const [refreshing, setRefreshing] = useState(false);
  const load = query.data;
  const detail = load?.kind === "ok" ? load.detail : null;
  const live = detail?.header.head_sha ?? null;

  if (bound === null && live !== null) {
    setBound(live);
  }

  const seed: PrChecksLoad | undefined = detail ? { kind: "ok", checks: detail.checks } : undefined;
  const polled = useQuery({
    ...prChecksQuery(session, projectId, number),
    enabled: detail !== null,
    initialData: seed,
    initialDataUpdatedAt: query.dataUpdatedAt,
  });

  /* a fresh detail read carries fresh checks */
  const envKey = session.environment.key;

  useEffect(() => {
    if (detail !== null) {
      const fresh: PrChecksLoad = { kind: "ok", checks: detail.checks };

      client.setQueryData(prChecksKey(envKey, projectId, number), fresh);
    }
  }, [client, envKey, projectId, number, detail]);

  async function refresh(): Promise<PrDetailLoad> {
    setRefreshing(true);

    try {
      return await refreshDetail(session, client, projectId, number);
    } finally {
      setRefreshing(false);
    }
  }

  const latest = polled.data?.kind === "ok" ? polled.data.checks : (detail?.checks ?? null);
  const checksHead = latest?.state === "ready" ? latest.data.head_sha : null;

  return {
    load,
    detail,
    checks: latest,
    bound,
    moved: seenHeadMoved(bound, [live, checksHead]),
    refreshing,
    readAt: query.dataUpdatedAt,
    refresh: () => void refresh(),
    reload: () =>
      void refresh().then((next) => {
        if (next.kind === "ok") {
          setBound(next.detail.header.head_sha);
          onRebound?.();
        }
      }),
  };
}
