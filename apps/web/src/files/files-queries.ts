import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { fileImageKey, fileTextKey } from "./file-read-keys.ts";

export function fileTextQuery(
  session: AppSession,
  conversationId: string,
  path: string,
  rootId: RootId,
) {
  return {
    queryKey: fileTextKey(session.environment.key, conversationId, path, rootId),
    queryFn: () => apiValue(session, session.api.readFile(conversationId, path, rootId)),
    retry: false,
  };
}

export function fileImageQuery(
  session: AppSession,
  conversationId: string,
  path: string,
  rootId: RootId,
) {
  return {
    queryKey: fileImageKey(session.environment.key, conversationId, path, rootId),
    queryFn: () => apiValue(session, session.api.readImage(conversationId, path, rootId)),
    retry: false,
  };
}
