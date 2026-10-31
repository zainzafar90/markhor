import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { chatKey } from "../environments/env-query-keys.ts";
import type { ListOptions } from "./files-api.ts";

const listingFamily = chatKey("files");

/* palette and links share the chat folder key */
export function listingKey(envKey: string, conversationId: string, rootId: RootId): unknown[] {
  const key = [...listingFamily(envKey, conversationId)];

  return rootId === null ? key : [...key, rootId];
}

/* reloads skip the server cache */
export function listRequest(rootId: RootId, hadData: boolean): Required<ListOptions> {
  return { rootId, fresh: hadData };
}
