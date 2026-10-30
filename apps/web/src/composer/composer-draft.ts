export const DRAFT_PREFIX = "markhor.draft:";

/* per device: survives a tab close and restart */
export function readDraft(conversationId: string): string {
  try {
    return localStorage.getItem(DRAFT_PREFIX + conversationId) ?? "";
  } catch {
    return "";
  }
}

/* throws when storage fails, unlike the typing path */
export function readSavedDraft(conversationId: string): string {
  return localStorage.getItem(DRAFT_PREFIX + conversationId) ?? "";
}

export function persistDraft(conversationId: string, text: string): void {
  if (text === "") {
    localStorage.removeItem(DRAFT_PREFIX + conversationId);
  } else {
    localStorage.setItem(DRAFT_PREFIX + conversationId, text);
  }
}

/* only typing may ignore storage failures */
export function writeDraft(conversationId: string, text: string): void {
  try {
    persistDraft(conversationId, text);
  } catch {
    return;
  }
}
