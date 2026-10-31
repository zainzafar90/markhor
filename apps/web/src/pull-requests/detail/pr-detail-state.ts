import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrChecks } from "../../contract/git/pull-request-checks-contract.ts";
import type { PrDetail } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrSection } from "../../contract/git/pull-request-facts-contract.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { seenHeadMoved } from "../pane/pr-poll.ts";
import {
  prChecksQuery,
  prDetailQuery,
  refreshDetail,
  type PrChecksLoad,
  type PrDetailLoad,
} from "../pane/pr-queries.ts";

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

  async function refresh(): Promise<PrDetailLoad> {
    setRefreshing(true);

    try {
      return await refreshDetail(session, client, projectId, number);
    } finally {
      setRefreshing(false);
    }
  }

  const reloadNow = (): void => {
    void refresh().then((next) => {
      if (next.kind === "ok") {
        setBound(next.detail.header.head_sha);
        onRebound?.();
      }
    });
  };
  const latestReload = useLatest(reloadNow);
  const reload = useCallback(() => latestReload.current(), [latestReload]);
  const polledNewer = polled.dataUpdatedAt >= query.dataUpdatedAt;
  const latest =
    polledNewer && polled.data?.kind === "ok" ? polled.data.checks : (detail?.checks ?? null);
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
    reload,
  };
}
