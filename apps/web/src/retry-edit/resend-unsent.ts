import { useSyncExternalStore } from "react";

import { memoryStorage, type StorageLike } from "../send/send-record.ts";
import { createUnsentStore, type Unsent } from "./resend-unsent-store.ts";

function pageStorage(): { storage: StorageLike; durable: boolean } {
  try {
    return { storage: window.localStorage, durable: true };
  } catch {
    return { storage: memoryStorage(), durable: false };
  }
}

const page = pageStorage();

export const resendUnsent = createUnsentStore(page.storage, page.durable);

if (typeof window !== "undefined") {
  window.addEventListener("storage", () => resendUnsent.refreshAll());
}

export function useUnsent(conversationId: string): readonly Unsent[] {
  return useSyncExternalStore(
    (listener) => resendUnsent.subscribe(conversationId, listener),
    () => resendUnsent.list(conversationId),
  );
}
