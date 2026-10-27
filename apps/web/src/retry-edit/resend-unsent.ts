import { useSyncExternalStore } from "react";

import { memoryStorage } from "../send/send-record.ts";
import { deviceStorageLike } from "../settings/device-storage.ts";
import { createUnsentStore, type Unsent } from "./resend-unsent-store.ts";

const page = deviceStorageLike();

export const resendUnsent = createUnsentStore(page ?? memoryStorage(), page !== null);

if (typeof window !== "undefined") {
  window.addEventListener("storage", () => resendUnsent.refreshAll());
}

export function useUnsent(conversationId: string): readonly Unsent[] {
  return useSyncExternalStore(
    (listener) => resendUnsent.subscribe(conversationId, listener),
    () => resendUnsent.list(conversationId),
  );
}
