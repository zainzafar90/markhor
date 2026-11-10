import { useQuery } from "@tanstack/react-query";

import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { IconChoice } from "./project-icon-contract.ts";

const FRESH_MS = 5 * 60_000;

export function projectIconsKey(envKey: string): readonly unknown[] {
  return ["project-icons", envKey];
}

async function iconMap(session: AppSession): Promise<Map<string, IconChoice>> {
  const reply = await apiValue(session, session.api.listProjectIcons());

  return new Map(reply.icons.map((each) => [each.project_id, each.icon]));
}

/* undefined: none chosen, or not loaded yet */
export function useProjectIconChoice(
  session: AppSession | undefined,
  projectId: string,
): IconChoice | undefined {
  const query = useQuery({
    queryKey: projectIconsKey(session?.environment.key ?? ""),
    queryFn: async () => (session ? iconMap(session) : new Map<string, IconChoice>()),
    enabled: session !== undefined,
    staleTime: FRESH_MS,
    retry: false,
  });

  return query.data?.get(projectId);
}
