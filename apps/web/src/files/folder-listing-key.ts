import type { RootId } from "../contract/folder-files-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";
import type { ListOptions } from "./files-api.ts";

/* palette and links share the chat folder key */
export function listingKey(envKey: string, conversationId: string, rootId: RootId): unknown[] {
  const key = [...envRootKey(envKey), "files", conversationId];

  return rootId === null ? key : [...key, rootId];
}

/* reloads skip the server cache */
export function listRequest(rootId: RootId, hadData: boolean): Required<ListOptions> {
  return { rootId, fresh: hadData };
}
