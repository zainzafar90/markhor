import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import { gitProgressKey } from "../environments/env-query-keys.ts";
import type { ProgressNote } from "./git-progress.ts";

/* fed only by events; nothing is fetched */
export function useGitProgress(conversationId: string): ProgressNote | null {
  const session = useAppSession();
  const query = useQuery<ProgressNote | null>({
    queryKey: gitProgressKey(session.environment.key, conversationId),
    queryFn: () => null,
    enabled: false,
    initialData: null,
    staleTime: Number.POSITIVE_INFINITY,
  });

  return query.data;
}
