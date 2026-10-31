import { parseJsonText, readExact, readUuid } from "../../contract/contract-reader.ts";
import type { StashSummary } from "../../contract/conversation/draft-stash-contract.ts";
import { keysWithPrefix } from "../../send/keys-with-prefix.ts";
import type { StorageLike } from "../../send/send-record.ts";

export type RestoreReceipt = {
  entry: StashSummary;
  requestId: string;
  received: boolean;
};

/* every receipt of one server's chats */
export function restoreServerPrefix(environmentKey: string): string {
  return `markhor.stash.restore.v1:${encodeURIComponent(environmentKey)}:`;
}

function restoreStoragePrefix(environmentKey: string, conversationId: string): string {
  return `${restoreServerPrefix(environmentKey)}${conversationId}:`;
}

export function restoreStorageKey(
  environmentKey: string,
  conversationId: string,
  stashId: string,
): string {
  return restoreStoragePrefix(environmentKey, conversationId) + stashId;
}

function readReceipt(value: unknown): RestoreReceipt {
  const receipt = readExact(value, "restore", ["entry", "requestId", "received"]);
  const entry = readExact(receipt.raw("entry"), "restore.entry", [
    "stash_id",
    "preview",
    "bytes",
    "saved_at",
  ]);

  return {
    requestId: readUuid(receipt, "requestId"),
    received: receipt.bool("received"),
    entry: {
      stash_id: readUuid(entry, "stash_id"),
      preview: entry.str("preview"),
      bytes: entry.uint("bytes"),
      saved_at: entry.str("saved_at"),
    },
  };
}

export function storedRestore(storage: StorageLike, key: string): RestoreReceipt | null {
  const raw = storage.getItem(key);

  if (raw === null) {
    return null;
  }

  const parsed = parseJsonText(readReceipt, raw);

  if (!parsed.ok || !key.endsWith(`:${parsed.value.entry.stash_id}`)) {
    throw new Error("Couldn't read this pending restore. Its saved record was left unchanged.");
  }

  return parsed.value;
}

export function pendingRestores(
  storage: StorageLike,
  environmentKey: string,
  conversationId: string,
): StashSummary[] {
  const prefix = restoreStoragePrefix(environmentKey, conversationId);
  const entries: StashSummary[] = [];

  for (const key of keysWithPrefix(storage, prefix)) {
    const receipt = storedRestore(storage, key);

    if (receipt !== null) {
      entries.push(receipt.entry);
    }
  }

  return entries;
}
