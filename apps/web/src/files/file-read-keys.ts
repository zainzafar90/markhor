import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { chatKey } from "../environments/env-query-keys.ts";

const textFamily = chatKey("file");

const imageFamily = chatKey("file-image");

function readKey(
  family: typeof textFamily,
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[] {
  const key = [...family(envKey, conversationId), path];

  return rootId === null ? key : [...key, rootId];
}

export function fileTextKey(
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[] {
  return readKey(textFamily, envKey, conversationId, path, rootId);
}

export function fileImageKey(
  envKey: string,
  conversationId: string,
  path: string,
  rootId: RootId,
): unknown[] {
  return readKey(imageFamily, envKey, conversationId, path, rootId);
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
