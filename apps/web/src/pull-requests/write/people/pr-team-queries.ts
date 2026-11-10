import type { PrTeamList } from "../../../contract/git/team/pull-request-team-contract.ts";
import { prTeamsKey } from "../../../environments/env-query-keys.ts";
import type { PrSession } from "../../pane/pr-queries.ts";

const NONE: PrTeamList = { environment_id: "", org: "", teams: [] };

/* a failure shows nothing extra; it is logged */
async function loadTeams(session: PrSession, projectId: string): Promise<PrTeamList> {
  const result = await session.api.getPrTeams(projectId);

  if (result.kind === "ok") {
    return result.value;
  }

  console.error("markhor: could not list reviewer teams", result.kind);

  return NONE;
}

/* read once when the picker opens; no polling */
export function prTeamsQuery(session: PrSession, projectId: string, enabled: boolean) {
  return {
    queryKey: prTeamsKey(session.environment.key, projectId),
    enabled,
    staleTime: Infinity,
    retry: false,
    refetchOnWindowFocus: false,
    queryFn: () => loadTeams(session, projectId),
  };
}
