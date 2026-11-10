import type { ApiResult } from "../../../api/api-result.ts";
import type { PrTeamList } from "../../../contract/git/team/pull-request-team-contract.ts";
import { prTeamsKey } from "../../../environments/env-query-keys.ts";
import type { PrSession } from "../../pane/pr-queries.ts";

/* failure stays an error, never cached */
export function teamsOrThrow(result: ApiResult<PrTeamList>): PrTeamList {
  if (result.kind === "ok") {
    return result.value;
  }

  throw new Error(`could not list reviewer teams: ${result.kind}`);
}

/* read when the picker opens; no polling */
export function prTeamsQuery(session: PrSession, projectId: string, enabled: boolean) {
  return {
    queryKey: prTeamsKey(session.environment.key, projectId),
    enabled,
    staleTime: Infinity,
    retry: false,
    refetchOnWindowFocus: false,
    queryFn: async () => teamsOrThrow(await session.api.getPrTeams(projectId)),
  };
}
