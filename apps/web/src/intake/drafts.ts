// Unsent drafts live in sessionStorage: tab-local, kept across reload, and
// never submitted by anything except an explicit send in this tab.

import type { KeyValueStorage } from "./pending-store";

const PREFIX = "zenro.intake.v1.draft.";

export function loadDraft(storage: KeyValueStorage, targetKey: string): string {
  try {
    return storage.getItem(PREFIX + encodeURIComponent(targetKey)) ?? "";
  } catch {
    return "";
  }
}

export function saveDraft(storage: KeyValueStorage, targetKey: string, text: string): void {
  const key = PREFIX + encodeURIComponent(targetKey);
  try {
    if (text) storage.setItem(key, text);
    else storage.removeItem(key);
  } catch {
    // Draft persistence is best effort; the text stays in the editor.
  }
}
