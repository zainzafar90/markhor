import { useQueries, type UseQueryResult } from "@tanstack/react-query";
import { useCallback } from "react";

import type { Project } from "../contract/workspace/project-contract.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { projectsQuery, type ProjectPages } from "../projects/use-projects.ts";
import { projectsLoad, type ProjectsLoad } from "./palette-note.ts";

export const PALETTE_PROJECT_PAGES = 10;

export type PaletteProjects = {
  byEnv: ReadonlyMap<string, readonly Project[]>;
  load: ProjectsLoad;
  retry(): void;
};

function projectsByEnv(
  keys: readonly string[],
  results: readonly UseQueryResult<ProjectPages>[],
): Map<string, readonly Project[]> {
  const byEnv = new Map<string, readonly Project[]>();

  results.forEach((result, at) => {
    const key = keys[at];

    if (key !== undefined && result.data) {
      byEnv.set(key, result.data.projects);
    }
  });

  return byEnv;
}

/* never the sidebar's filtered, paged list */
export function usePaletteProjects(): PaletteProjects {
  const { sessions } = useEnvironments();
  const combine = useCallback(
    (results: UseQueryResult<ProjectPages>[]): PaletteProjects => ({
      byEnv: projectsByEnv(
        sessions.map((session) => session.environment.key),
        results,
      ),
      load: projectsLoad(results),
      retry: () => {
        for (const result of results) {
          if (result.isError) {
            void result.refetch();
          }
        }
      },
    }),
    [sessions],
  );

  return useQueries({
    queries: sessions.map((session) => projectsQuery(session, "", PALETTE_PROJECT_PAGES)),
    combine,
  });
}
