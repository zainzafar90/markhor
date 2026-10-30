import { uuidV7 } from "../../api/uuid-v7.ts";
import { failureMessage } from "../../api/markhor-api.ts";
import type { StashSummary } from "../../contract/draft-stash-contract.ts";
import type { StorageLike } from "../../send/send-record.ts";
import type { StashApi } from "./stash-api.ts";
import { restoreStorageKey, storedRestore } from "./stash-restore-storage.ts";

export type StashRestore = {
  api: StashApi;
  storage: StorageLike;
  environmentKey: string;
  conversationId: string;
  entry: StashSummary;
  canReceive(): boolean;
  reportUnauthorized(): void;
  /* must persist the draft before returning */
  apply(text: string): void;
};

export async function restoreStashedDraft(options: StashRestore): Promise<void> {
  const { api, storage, environmentKey, conversationId, entry } = options;
  const key = restoreStorageKey(environmentKey, conversationId, entry.stash_id);
  const receipt = storedRestore(storage, key) ?? {
    entry,
    requestId: uuidV7(),
    received: false,
  };

  storage.setItem(key, JSON.stringify(receipt));

  if (!receipt.received) {
    const result = await api.takeStash(entry.stash_id, receipt.requestId);

    if (result.kind !== "ok") {
      if (result.kind === "rejected" && result.status === 404) {
        storage.removeItem(key);
      }

      throw new Error(failureMessage(result, options.reportUnauthorized));
    }

    if (!options.canReceive()) {
      throw new Error("Open this chat again to finish restoring.");
    }

    options.apply(result.value.text);
    receipt.received = true;
    storage.setItem(key, JSON.stringify(receipt));
  }

  const acknowledged = await api.acknowledgeStash(entry.stash_id, receipt.requestId);

  if (acknowledged.kind !== "ok") {
    throw new Error(failureMessage(acknowledged, options.reportUnauthorized));
  }

  storage.removeItem(key);
}
