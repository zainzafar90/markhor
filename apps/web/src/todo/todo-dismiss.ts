import { useState } from "react";

import { deviceStorage, type SettingStorage } from "../settings/device-storage.ts";

export const TODO_DISMISSED_PREFIX = "markhor.todo.dismissed.";

/* short and stable; the list itself can be 50 KB */
export function signatureHash(signature: string): string {
  let hash = 5381;

  for (let index = 0; index < signature.length; index += 1) {
    hash = (hash * 33) ^ signature.charCodeAt(index);
  }

  return (hash >>> 0).toString(36);
}

/* a view convenience; unreadable storage shows the list */
export function readDismissed(
  storage: SettingStorage | null,
  conversationId: string,
): string | null {
  try {
    return storage?.getItem(TODO_DISMISSED_PREFIX + conversationId) ?? null;
  } catch {
    return null;
  }
}

function saveDismissed(storage: SettingStorage | null, conversationId: string, hash: string): void {
  try {
    storage?.setItem(TODO_DISMISSED_PREFIX + conversationId, hash);
  } catch {
    /* still hidden for this visit */
  }
}

/* holds until the agent writes a different list */
export function useTodoDismissal(
  conversationId: string,
  signature: string,
): [dismissed: boolean, dismiss: () => void] {
  const hash = signatureHash(signature);
  const [hidden, setHidden] = useState(() => readDismissed(deviceStorage(), conversationId));

  return [
    hidden === hash,
    () => {
      saveDismissed(deviceStorage(), conversationId, hash);
      setHidden(hash);
    },
  ];
}
