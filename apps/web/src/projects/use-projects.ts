import { keepPreviousData } from "@tanstack/react-query";

import type { Project } from "../contract/project-contract.ts";
import { failureMessage } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { projectsKey } from "../environments/env-query-keys.ts";

export type ProjectPages = { projects: Project[]; more: boolean };

/* ponytail: refetches earlier pages on show more; per-env infinite query if deep paging matters */
export function projectsQuery(session: AppSession, q: string, pages: number) {
  return {
    queryKey: projectsKey(session.environment.key, q, pages),
    placeholderData: keepPreviousData,
    queryFn: async (): Promise<ProjectPages> => {
      const projects: Project[] = [];
      let cursor: string | null = null;

      for (let page = 0; page < pages; page += 1) {
        const result = await session.api.listProjects({ q, cursor });

        if (result.kind !== "ok") {
          throw new Error(failureMessage(result, session.reportUnauthorized));
        }

        projects.push(...result.value.projects);
        cursor = result.value.next_cursor;

        if (cursor === null) {
          return { projects, more: false };
        }
      }

      return { projects, more: true };
    },
  };
}
