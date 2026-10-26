import type { RootId } from "../contract/folder-files-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

function readKey(
  family: string,
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[] {
  const key = [...envRootKey(envKey), family, conversationId, path];

  return rootId === null ? key : [...key, rootId];
}

export function fileTextKey(
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[] {
  return readKey("file", envKey, conversationId, path, rootId);
}

export function fileImageKey(
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[] {
  return readKey("file-image", envKey, conversationId, path, rootId);
}

export function readKeysFor(
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[][] {
  return [
    fileTextKey(envKey, conversationId, path, rootId),
    fileImageKey(envKey, conversationId, path, rootId),
  ];
}
