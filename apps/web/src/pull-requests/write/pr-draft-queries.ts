import type { PrDraftKind, PrDraftList } from "../../contract/git/pull-request-draft-contract.ts";
import { prDraftsKey } from "../../environments/env-query-keys.ts";
import { settled, type Failed } from "../../git/turn-load.ts";
import type { PrSession } from "../pane/pr-queries.ts";

export type PrDraftsLoad = { kind: "ok"; list: PrDraftList } | Failed<PrDraftList>;

export type PrDraftKey = {
  projectId: string;
  number: number;
  kind: PrDraftKind;
  threadId: string | null;
};

const STALE_MS = 30_000;

export function prDraftsQuery(session: PrSession, projectId: string, number: number) {
  return {
    queryKey: prDraftsKey(session.environment.key, projectId, number),
    staleTime: STALE_MS,
    queryFn: async (): Promise<PrDraftsLoad> => {
      const result = await session.api.getPrDrafts(projectId, number);

      return settled(session, result, (list) => ({ kind: "ok", list }));
    },
  };
}
