import { useSyncExternalStore } from "react";

import { createUnsentStore, type Unsent } from "./resend-unsent-store.ts";

/* per device, like the text draft */
export const resendUnsent = createUnsentStore({
  getItem: (key) => localStorage.getItem(key),
  setItem: (key, value) => localStorage.setItem(key, value),
  removeItem: (key) => localStorage.removeItem(key),
});

export function useUnsent(conversationId: string): Unsent | null {
  return useSyncExternalStore(
    (listener) => resendUnsent.subscribe(conversationId, listener),
    () => resendUnsent.read(conversationId),
  );
}
