import { useSyncExternalStore } from "react";

import { memoryStorage, type StorageLike } from "../send/send-record.ts";
import { createUnsentStore, type Unsent } from "./resend-unsent-store.ts";

function pageStorage(): StorageLike {
  try {
    return window.localStorage;
  } catch {
    return memoryStorage();
  }
}

export const resendUnsent = createUnsentStore(pageStorage());

export function useUnsent(conversationId: string): readonly Unsent[] {
  return useSyncExternalStore(
    (listener) => resendUnsent.subscribe(conversationId, listener),
    () => resendUnsent.list(conversationId),
  );
}
