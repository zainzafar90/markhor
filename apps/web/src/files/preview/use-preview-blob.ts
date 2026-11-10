import { useQuery } from "@tanstack/react-query";

import { apiValue } from "../../api/api-value.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { RootId } from "../../contract/workspace/folder-files-contract.ts";
import { chatKey } from "../../environments/env-query-keys.ts";

const mediaFamily = chatKey("file-media");

/* bytes are dropped when the view closes */
export function usePreviewBlob(conversationId: string, path: string, rootId: RootId) {
  const session = useAppSession();

  return useQuery({
    queryKey: [...mediaFamily(session.environment.key, conversationId), path, rootId],
    queryFn: () =>
      apiValue(session, session.api.readMedia(conversationId, path, rootId ?? undefined)),
    gcTime: 0,
    retry: false,
  });
}
