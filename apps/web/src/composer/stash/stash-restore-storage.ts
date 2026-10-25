import { parseJsonText, readExact, readUuid } from "../../contract/contract-reader.ts";
import type { StashSummary } from "../../contract/draft-stash-contract.ts";
import type { StorageLike } from "../../send/send-record.ts";

export type RestoreReceipt = {
  entry: StashSummary;
  requestId: string;
  received: boolean;
};

function restoreStoragePrefix(environmentKey: string, conversationId: string): string {
  return `zenro.stash.restore.v1:${encodeURIComponent(environmentKey)}:${conversationId}:`;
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

  for (let at = 0; at < storage.length; at += 1) {
    const key = storage.key(at);

    if (key?.startsWith(prefix)) {
      const receipt = storedRestore(storage, key);

      if (receipt !== null) {
        entries.push(receipt.entry);
      }
    }
  }

  return entries;
}
