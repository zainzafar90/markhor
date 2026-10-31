import { useInfiniteQuery } from "@tanstack/react-query";

import type { BrowsePage } from "../contract/workspace/browse-contract.ts";
import type { AppSession } from "../app/app-session.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";

const FIRST_PAGE: string | null = null;

/* one directory read per page; never a walk */
export function useFolderBrowser(session: AppSession, path: string, q: string) {
  return useInfiniteQuery({
    queryKey: ["env", session.environment.key, "browse", path, q],
    initialPageParam: FIRST_PAGE,
    getNextPageParam: (last: BrowsePage) => last.next_cursor,
    queryFn: async ({ pageParam }): Promise<BrowsePage> => {
      const result = await session.api.browse({ path, q, cursor: pageParam });

      if (result.kind !== "ok") {
        if (result.kind === "rejected" && result.status === 401) {
          session.reportUnauthorized();
        }

        throw new Error(workspaceErrorCopy(result, { envLabel: session.environment.label }));
      }

      return result.value;
    },
  });
}
